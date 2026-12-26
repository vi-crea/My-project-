use crate::rules::{Rule, RuleType};
use std::net::IpAddr;

fn valid_domain(domain: &str) -> bool {
    if domain.is_empty() || domain.len() > 253 {
        return false;
    }

    if domain.parse::<IpAddr>().is_ok() {
        return false;
    }

    domain.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    })
}

fn parse_line(line: &str) -> Option<Rule> {
    let line = line.trim();

    if line.is_empty()
        || line.starts_with('!')
        || line.starts_with('#')
        || line.contains("##")
        || line.contains("#@#")
    {
        return None;
    }

    let parts: Vec<&str> = line.split_whitespace().collect();

    // Hosts format: 0.0.0.0 example.com
    if parts.len() >= 2 && (parts[0] == "0.0.0.0" || parts[0] == "127.0.0.1" || parts[0] == "::") {
        let domain = parts[1];

        if valid_domain(domain) {
            return Some(Rule::new(domain, RuleType::Block));
        }

        return None;
    }

    // Adblock Plus domain rules
    let (rule_type, rule) = if let Some(value) = line.strip_prefix("@@||") {
        (RuleType::Allow, value)
    } else if let Some(value) = line.strip_prefix("||") {
        (RuleType::Block, value)
    } else {
        return None;
    };

    let domain = rule
        .split(['^', '/', '$', '|', '?', '*'])
        .next()
        .unwrap_or("")
        .trim();

    if valid_domain(domain) {
        Some(Rule::new(domain, rule_type))
    } else {
        None
    }
}

pub fn parse_rules(content: &str) -> Vec<Rule> {
    content.lines().filter_map(parse_line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_block_rule() {
        let rules = parse_rules("||ads.example.com^");
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].rule_type, RuleType::Block);
    }

    #[test]
    fn parses_allow_rule() {
        let rules = parse_rules("@@||safe.example.com^");
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].rule_type, RuleType::Allow);
    }

    #[test]
    fn parses_hosts_rule() {
        let rules = parse_rules("0.0.0.0 ads.example.com");
        assert_eq!(rules.len(), 1);
    }

    #[test]
    fn ignores_comments() {
        assert!(parse_rules("! comment\n# comment").is_empty());
    }

    #[test]
    fn ignores_cosmetic_rules() {
        assert!(parse_rules("example.com##.advertisement").is_empty());
    }

    #[test]
    fn ignores_invalid_domains() {
        assert!(parse_rules("||bad domain^").is_empty());
    }

    #[test]
    fn supports_filter_options() {
        let rules = parse_rules("||ads.example.com^$third-party");
        assert_eq!(rules.len(), 1);
    }
}
