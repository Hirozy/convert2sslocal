use crate::error::{ConversionError, Result};
use crate::models::clash::{ClashProxy, ClashSubscription};

pub fn parse_clash(data: &str) -> Result<Vec<ClashProxy>> {
    // Try to parse as YAML first, then JSON
    if let Ok(subscription) = serde_yaml::from_str::<ClashSubscription>(data) {
        return Ok(subscription.get_proxies());
    }

    if let Ok(subscription) = serde_json::from_str::<ClashSubscription>(data) {
        return Ok(subscription.get_proxies());
    }

    Err(ConversionError::ParseError(
        "Failed to parse as YAML or JSON".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_json_array() {
        let json = r#"
            [
                {
                    "name": "test-proxy",
                    "type": "ss",
                    "server": "example.com",
                    "port": 8388,
                    "password": "pass123",
                    "method": "aes-256-gcm"
                }
            ]
        "#;

        let proxies = parse_clash(json).unwrap();
        assert_eq!(proxies.len(), 1);
        assert_eq!(proxies[0].name, "test-proxy");
        assert_eq!(proxies[0].server, "example.com");
    }

    #[test]
    fn test_parse_yaml_array() {
        let yaml = r#"
            - name: test-proxy
              type: ss
              server: example.com
              port: 8388
              password: pass123
              method: aes-256-gcm
        "#;

        let proxies = parse_clash(yaml).unwrap();
        assert_eq!(proxies.len(), 1);
        assert_eq!(proxies[0].name, "test-proxy");
    }
}
