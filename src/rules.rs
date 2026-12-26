#[derive(Debug, Clone, PartialEq)]
pub enum RuleType {
    Block,
    Allow,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub domain: String,
    pub rule_type: RuleType,
}

impl Rule {
    pub fn new(domain: &str, rule_type: RuleType) -> Self {
        Self {
            domain: domain.trim().trim_matches('.').to_ascii_lowercase(),
            rule_type,
        }
    }

    pub fn matches(&self, domain: &str) -> bool {
        let domain = domain.trim_end_matches('.').to_ascii_lowercase();

        domain == self.domain || domain.ends_with(&format!(".{}", self.domain))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_subdomains() {
        let rule = Rule::new("example.com", RuleType::Block);
        assert!(rule.matches("ads.example.com"));
    }

    #[test]
    fn does_not_match_unrelated_domains() {
        let rule = Rule::new("example.com", RuleType::Block);
        assert!(!rule.matches("notexample.com"));
    }
}
