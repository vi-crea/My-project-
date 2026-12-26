use crate::rules::{Rule, RuleType};
use crate::statistics::Statistics;

#[derive(Debug, PartialEq)]
pub enum Decision {
    Block,
    Allow,
}

pub struct AdBlockEngine {
    rules: Vec<Rule>,
    statistics: Statistics,
}

impl AdBlockEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            statistics: Statistics::default(),
        }
    }

    pub fn check(&mut self, domain: &str) -> Decision {
        let matching: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|rule| rule.matches(domain))
            .collect();

        let decision = if matching
            .iter()
            .any(|rule| rule.rule_type == RuleType::Allow)
        {
            Decision::Allow
        } else if matching
            .iter()
            .any(|rule| rule.rule_type == RuleType::Block)
        {
            Decision::Block
        } else {
            Decision::Allow
        };

        match decision {
            Decision::Block => self.statistics.record_blocked(),
            Decision::Allow => self.statistics.record_allowed(),
        }

        decision
    }

    pub fn statistics(&self) -> &Statistics {
        &self.statistics
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}
