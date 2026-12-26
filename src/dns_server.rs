use crate::engine::{AdBlockEngine, Decision};
use crate::parser::parse_rules;
use crate::rules::Rule;

use hickory_proto::op::{Message, MessageType, ResponseCode};
use hickory_proto::rr::{Name, RData, Record, RecordType};
use hickory_proto::serialize::binary::BinDecodable;

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const ADDRESS: &str = "0.0.0.0:5353";
const UPSTREAM: &str = "1.1.1.1:53";
const CACHE_SECONDS: u64 = 60;

struct CacheEntry {
    packet: Vec<u8>,
    expires: Instant,
}

type SharedEngine = Arc<Mutex<AdBlockEngine>>;
type SharedCache = Arc<Mutex<HashMap<String, CacheEntry>>>;

fn load_rules() -> Vec<Rule> {
    let mut rules = Vec::new();

    for path in ["filters/default.txt", "filters/custom.txt"] {
        if let Ok(content) = fs::read_to_string(path) {
            rules.extend(parse_rules(&content));
        }
    }

    rules
}

fn forward(packet: &[u8], upstream: SocketAddr) -> Option<Vec<u8>> {
    let backup: SocketAddr = "8.8.8.8:53".parse().ok()?;
    let servers = [upstream, backup];

    for server in servers {
        let result = (|| {
            let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
            socket.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
            socket.send_to(packet, server).ok()?;

            let mut buffer = [0u8; 4096];
            let (size, _) = socket.recv_from(&mut buffer).ok()?;

            if size < 12 {
                return None;
            }

            let response = Message::from_vec(&buffer[..size]).ok()?;

            if response.message_type() != MessageType::Response {
                return None;
            }

            if response.id() != u16::from_be_bytes([packet[0], packet[1]]) {
                return None;
            }

            Some(buffer[..size].to_vec())
        })();

        if let Some(response) = result {
            println!("[DNS UPSTREAM] {server}");
            return Some(response);
        }

        eprintln!("[DNS FAILOVER] {server} unavailable");
    }

    eprintln!("[DNS ERROR] All upstream servers failed");
    None
}

fn process_packet(
    packet: &[u8],
    engine: &SharedEngine,
    cache: &SharedCache,
    upstream: SocketAddr,
) -> Option<Vec<u8>> {
    let request = Message::from_vec(packet).ok()?;

    if request.message_type() != MessageType::Query {
        return None;
    }

    let question = request.queries().first()?.clone();
    let domain = question.name().to_ascii();
    let clean_domain = domain.trim_end_matches('.').to_lowercase();

    let key = format!(
        "{}:{:?}:{:?}",
        clean_domain,
        question.query_type(),
        question.query_class()
    );

    if let Ok(mut entries) = cache.lock() {
        entries.retain(|_, entry| entry.expires > Instant::now());

        if let Some(entry) = entries.get(&key) {
            let mut response = entry.packet.clone();
            if response.len() >= 2 {
                response[0..2].copy_from_slice(&request.id().to_be_bytes());
                println!("[CACHE] {domain}");
                return Some(response);
            }
        }
    }

    let decision = engine.lock().ok()?.check(&clean_domain);

    let response = match decision {
        Decision::Block => {
            println!("[BLOCKED] {domain}");

            let mut message = Message::new();
            message.set_id(request.id());
            message.set_message_type(MessageType::Response);
            message.set_op_code(request.op_code());
            message.set_recursion_desired(request.recursion_desired());
            message.set_recursion_available(false);
            message.set_response_code(ResponseCode::NoError);
            message.add_query(question.clone());

            if let Ok(name) = Name::from_ascii(domain.as_str()) {
                match question.query_type() {
                    RecordType::A => {
                        message.add_answer(Record::from_rdata(
                            name,
                            CACHE_SECONDS as u32,
                            RData::A("0.0.0.0".parse().ok()?),
                        ));
                    }
                    RecordType::AAAA => {
                        message.add_answer(Record::from_rdata(
                            name,
                            CACHE_SECONDS as u32,
                            RData::AAAA("::".parse().ok()?),
                        ));
                    }
                    _ => {}
                }
            }

            message.to_vec().ok()?
        }

        Decision::Allow => {
            println!("[FORWARDED] {domain}");
            forward(packet, upstream)?
        }
    };

    if let Ok(mut entries) = cache.lock() {
        if entries.len() >= 10_000 {
            entries.clear();
        }

        entries.insert(
            key,
            CacheEntry {
                packet: response.clone(),
                expires: Instant::now() + Duration::from_secs(CACHE_SECONDS),
            },
        );
    }

    Some(response)
}

fn handle_tcp(
    mut stream: TcpStream,
    engine: SharedEngine,
    cache: SharedCache,
    upstream: SocketAddr,
) {
    let mut length = [0u8; 2];

    loop {
        if stream.read_exact(&mut length).is_err() {
            break;
        }

        let size = u16::from_be_bytes(length) as usize;

        if size == 0 || size > 4096 {
            break;
        }

        let mut packet = vec![0u8; size];

        if stream.read_exact(&mut packet).is_err() {
            break;
        }

        let Some(response) = process_packet(&packet, &engine, &cache, upstream) else {
            break;
        };

        let response_length = (response.len() as u16).to_be_bytes();

        if stream.write_all(&response_length).is_err() || stream.write_all(&response).is_err() {
            break;
        }
    }
}

pub fn start() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Arc::new(Mutex::new(AdBlockEngine::new(load_rules())));
    let cache = Arc::new(Mutex::new(HashMap::new()));
    let upstream: SocketAddr = UPSTREAM.parse()?;

    let tcp_listener = TcpListener::bind(ADDRESS)?;
    let udp_socket = UdpSocket::bind(ADDRESS)?;

    let tcp_engine = Arc::clone(&engine);
    let tcp_cache = Arc::clone(&cache);

    thread::spawn(move || {
        println!("[TCP] DNS server listening on {ADDRESS}");

        for connection in tcp_listener.incoming() {
            match connection {
                Ok(stream) => {
                    let engine = Arc::clone(&tcp_engine);
                    let cache = Arc::clone(&tcp_cache);

                    thread::spawn(move || {
                        handle_tcp(stream, engine, cache, upstream);
                    });
                }
                Err(error) => eprintln!("[TCP] {error}"),
            }
        }
    });

    println!("[UDP] DNS server listening on {ADDRESS}");
    println!("Upstream: {UPSTREAM}");

    let mut buffer = [0u8; 4096];

    loop {
        let (size, client) = udp_socket.recv_from(&mut buffer)?;

        if let Some(response) = process_packet(&buffer[..size], &engine, &cache, upstream) {
            let _ = udp_socket.send_to(&response, client);
        }
    }
}
