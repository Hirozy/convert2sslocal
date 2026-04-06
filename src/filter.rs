use crate::error::Result;
use crate::models::clash::ClashProxy;
use regex::Regex;

pub fn filter_proxies(proxies: Vec<ClashProxy>, pattern: &str) -> Result<Vec<ClashProxy>> {
    let re = Regex::new(pattern)?;

    let filtered = proxies
        .into_iter()
        .filter(|proxy| re.is_match(&proxy.name))
        .collect();

    Ok(filtered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_proxy(name: &str) -> ClashProxy {
        ClashProxy {
            name: name.to_string(),
            proxy_type: "ss".to_string(),
            server: "example.com".to_string(),
            port: 8388,
            password: None,
            method: None,
            cipher: None,
            extra: HashMap::new(),
        }
    }

    #[test]
    fn test_filter_by_keyword() {
        let proxies = vec![
            create_test_proxy("us-server-1"),
            create_test_proxy("uk-server-2"),
            create_test_proxy("us-server-3"),
        ];

        let filtered = filter_proxies(proxies, "us").unwrap();
        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.name.contains("us")));
    }

    #[test]
    fn test_filter_by_regex() {
        let proxies = vec![
            create_test_proxy("server-101"),
            create_test_proxy("server-202"),
            create_test_proxy("other-server"),
        ];

        let filtered = filter_proxies(proxies, r"server-\d{3}").unwrap();
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_filter_no_matches() {
        let proxies = vec![create_test_proxy("test-1"), create_test_proxy("test-2")];

        let filtered = filter_proxies(proxies, "nonexistent").unwrap();
        assert_eq!(filtered.len(), 0);
    }
}
