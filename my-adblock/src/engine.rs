
use crate::rules::{Rule, RuleType};

#[derive(Debug, PartialEq)]
pub enum Decision {
    Block,
    Allow,
}

pub struct AdBlockEngine {
    rules: Vec<Rule>,
}

impl AdBlockEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self { rules }
    }

    pub fn check(&self, domain: &str) -> Decision {
        let mut decision = Decision::Allow;

        for rule in &self.rules {
            if rule.matches(domain) {
                match rule.rule_type {
                    RuleType::Block => decision = Decision::Block,
                    RuleType::Allow => decision = Decision::Allow,
                }
            }
        }

        decision
    }
}

