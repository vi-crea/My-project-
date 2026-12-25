use crate::rules::{Rule, RuleType};

pub fn parse_rules(content: &str) -> Vec<Rule> {
    content.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<Rule> {
    let line = line.trim();

    if line.is_empty()
        || line.starts_with('!')
        || line.starts_with('#')
    {
        return None;
    }

    // Hosts-file format: 0.0.0.0 example.com
    let parts: Vec<&str> = line.split_whitespace().collect();

    if parts.len() >= 2
        && (parts[0] == "0.0.0.0" || parts[0] == "127.0.0.1")
    {
        let domain = parts[1];

        if domain.contains('.') && !domain.starts_with('#') {
            return Some(Rule::new(domain, RuleType::Block));
        }

        return None;
    }

    // Basic Adblock Plus domain rules
    let (rule_type, rule) = if let Some(value) = line.strip_prefix("@@||") {
        (RuleType::Allow, value)
    } else if let Some(value) = line.strip_prefix("||") {
        (RuleType::Block, value)
    } else {
        return None;
    };

    let domain = rule
        .split(['^', '/', '$', '|'])
        .next()
        .unwrap_or("")
        .trim();

    if domain.is_empty() || !domain.contains('.') {
        return None;
    }

    Some(Rule::new(domain, rule_type))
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
    fn parses_hosts_file() {
        let rules = parse_rules("0.0.0.0 ads.example.com");
        assert_eq!(rules.len(), 1);
    }
}
