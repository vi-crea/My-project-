use crate::engine::{AdBlockEngine, Decision};
use crate::parser::parse_rules;

use hickory_proto::op::{Message, MessageType, ResponseCode};
use hickory_proto::rr::{Name, RData, Record, RecordType};
use hickory_proto::serialize::binary::BinDecodable;

use std::fs;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

const LISTEN_ADDRESS: &str = "0.0.0.0:5353";
const UPSTREAM_DNS: &str = "1.1.1.1:53";

fn load_rules() -> Vec<crate::rules::Rule> {
    let mut rules = Vec::new();

    for path in ["filters/default.txt", "filters/custom.txt"] {
        match fs::read_to_string(path) {
            Ok(content) => rules.extend(parse_rules(&content)),
            Err(error) => eprintln!("Could not load {path}: {error}"),
        }
    }

    rules
}

fn forward_dns(packet: &[u8], upstream: SocketAddr) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(4)))?;
    socket.send_to(packet, upstream)?;

    let mut buffer = [0u8; 4096];
    let (size, _) = socket.recv_from(&mut buffer)?;

    Ok(buffer[..size].to_vec())
}

pub fn start() -> Result<(), Box<dyn std::error::Error>> {
    let rules = load_rules();
    let mut engine = AdBlockEngine::new(rules);

    let upstream: SocketAddr = UPSTREAM_DNS.parse()?;
    let socket = UdpSocket::bind(LISTEN_ADDRESS)?;

    println!("My Adblock DNS server");
    println!("Listening on {LISTEN_ADDRESS}");
    println!("Upstream DNS: {UPSTREAM_DNS}");
    println!("Loaded {} rules", engine.rule_count());

    let mut buffer = [0u8; 4096];

    loop {
        let (size, client) = socket.recv_from(&mut buffer)?;
        let packet = &buffer[..size];

        let request = match Message::from_vec(packet) {
            Ok(message) => message,
            Err(error) => {
                eprintln!("Invalid DNS packet: {error}");
                continue;
            }
        };

        let Some(question) = request.queries().first() else {
            continue;
        };

        let domain = question.name().to_ascii();
        let decision = engine.check(domain.trim_end_matches('.'));

        match decision {
            Decision::Block => {
                println!("[BLOCKED] {domain}");

                let mut response = Message::new();
                response.set_id(request.id());
                response.set_message_type(MessageType::Response);
                response.set_op_code(request.op_code());
                response.set_recursion_desired(request.recursion_desired());
                response.set_recursion_available(false);
                response.set_response_code(ResponseCode::NoError);
                response.add_query(question.clone());

                if question.query_type() == RecordType::A {
                    if let Ok(name) = Name::from_ascii(domain.as_str()) {
                        let record =
                            Record::from_rdata(name, 60, RData::A("0.0.0.0".parse().unwrap()));
                        response.add_answer(record);
                    }
                }

                if let Ok(bytes) = response.to_vec() {
                    let _ = socket.send_to(&bytes, client);
                }
            }

            Decision::Allow => {
                println!("[FORWARDED] {domain}");

                match forward_dns(packet, upstream) {
                    Ok(response) => {
                        let _ = socket.send_to(&response, client);
                    }
                    Err(error) => {
                        eprintln!("DNS forwarding failed for {domain}: {error}");
                    }
                }
            }
        }

        let stats = engine.statistics();

        println!(
            "Stats: blocked={}, forwarded={}, total={}",
            stats.blocked,
            stats.allowed,
            stats.total()
        );
    }
}
