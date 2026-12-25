
mod engine;
mod rules;

use engine::AdBlockEngine;
use rules::{Rule, RuleType};

fn main() {
    let rules = vec![
        Rule::new("ads.example.com", RuleType::Block),
        Rule::new("tracking.example.com", RuleType::Block),
        Rule::new("safe.example.com", RuleType::Allow),
    ];

    let engine = AdBlockEngine::new(rules);

    let domains = [
        "ads.example.com",
        "tracking.example.com",
        "safe.example.com",
        "google.com",
    ];

    for domain in domains {
        println!("{} -> {:?}", domain, engine.check(domain));
    }
}

