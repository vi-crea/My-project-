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

    pub fn add_rules(&mut self, rules: Vec<Rule>) {
        self.rules.extend(rules);
    }

    pub fn check(&mut self, domain: &str) -> Decision {
        let matching_rules: Vec<&Rule> = self.rules
            .iter()
            .filter(|rule| rule.matches(domain))
            .collect();

        // Allow rules take priority over block rules.
        let decision = if matching_rules.iter().any(
            |rule| rule.rule_type == RuleType::Allow
        ) {
            Decision::Allow
        } else if matching_rules.iter().any(
            |rule| rule.rule_type == RuleType::Block
        ) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_matching_domain() {
        let rule = Rule::new("ads.example.com", RuleType::Block);
        let mut engine = AdBlockEngine::new(vec![rule]);

        assert_eq!(engine.check("ads.example.com"), Decision::Block);
    }

    #[test]
    fn allows_exception() {
        let rules = vec![
            Rule::new("example.com", RuleType::Block),
            Rule::new("safe.example.com", RuleType::Allow),
        ];

        let mut engine = AdBlockEngine::new(rules);

        assert_eq!(engine.check("safe.example.com"), Decision::Allow);
    }
}
