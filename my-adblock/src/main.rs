mod dashboard;
mod dns_server;
mod engine;
mod parser;
mod rules;
mod statistics;

fn main() {
    dashboard::start();

    if let Err(error) = dns_server::start() {
        eprintln!("Server error: {error}");
        std::process::exit(1);
    }
}
