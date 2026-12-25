mod downloader;
mod engine;
mod parser;
mod rules;
mod statistics;

use engine::{AdBlockEngine, Decision};
use parser::parse_rules;
use std::fs;

fn load_filter(path: &str) -> Vec<rules::Rule> {
    match fs::read_to_string(path) {
        Ok(content) => parse_rules(&content),
        Err(_) => {
            println!("Filter file not found: {path}");
            Vec::new()
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.get(1).map(String::as_str) == Some("update") {
        if let Err(error) = downloader::download_filters() {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }

    let mut all_rules = load_filter("filters/default.txt");
    all_rules.extend(load_filter("filters/custom.txt"));

    let mut engine = AdBlockEngine::new(all_rules);

    println!("\n=== MY ADBLOCK ===");
    println!("Loaded rules: {}", engine.rule_count());

    let test_domains = [
        "ads.example.com",
        "tracking.example.com",
        "analytics.example.com",
        "safe.example.com",
        "google.com",
    ];

    println!("\nDomain checks:");

    for domain in test_domains {
        let decision = engine.check(domain);

        match decision {
            Decision::Block => println!("[BLOCKED] {domain}"),
            Decision::Allow => println!("[ALLOWED] {domain}"),
        }
    }

    let stats = engine.statistics();

    println!("\n=== STATISTICS ===");
    println!("Blocked: {}", stats.blocked);
    println!("Allowed: {}", stats.allowed);
    println!("Total:   {}", stats.total());
}
