use crate::error::Result;
use crate::models::shadowsocks::{ShadowsocksConfig, ShadowsocksServer};
use std::path::Path;

pub fn load_config(path: &Path) -> Result<ShadowsocksConfig> {
    if !path.exists() {
        return Ok(ShadowsocksConfig::new());
    }

    let content = std::fs::read_to_string(path)?;
    let config: ShadowsocksConfig = serde_yaml::from_str(&content)?;
    Ok(config)
}

pub fn save_config(path: &Path, config: &ShadowsocksConfig) -> Result<()> {
    let yaml = serde_yaml::to_string(config)?;
    std::fs::write(path, yaml)?;
    Ok(())
}

pub fn update_proxy_section(
    existing: &mut ShadowsocksConfig,
    new_servers: Vec<ShadowsocksServer>,
) {
    existing.servers = new_servers;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_load_nonexistent_file() {
        let config = load_config(Path::new("/tmp/nonexistent_file_xyz.yaml")).unwrap();
        assert_eq!(config.servers.len(), 0);
    }

    #[test]
    fn test_save_and_load() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("test.yaml");

        let mut config = ShadowsocksConfig::new();
        config.servers.push(ShadowsocksServer {
            server: "example.com".to_string(),
            server_port: 8388,
            password: "pass123".to_string(),
            method: "aes-256-gcm".to_string(),
            remarks: Some("test".to_string()),
            timeout: None,
        });

        save_config(&config_path, &config).unwrap();
        let loaded = load_config(&config_path).unwrap();

        assert_eq!(loaded.servers.len(), 1);
        assert_eq!(loaded.servers[0].server, "example.com");
    }

    #[test]
    fn test_update_proxy_section() {
        let mut existing = ShadowsocksConfig::new();
        existing.servers.push(ShadowsocksServer {
            server: "old.com".to_string(),
            server_port: 8388,
            password: "old".to_string(),
            method: "aes-256-gcm".to_string(),
            remarks: None,
            timeout: None,
        });

        let new_servers = vec![ShadowsocksServer {
            server: "new.com".to_string(),
            server_port: 9000,
            password: "new".to_string(),
            method: "aes-256-gcm".to_string(),
            remarks: None,
            timeout: None,
        }];

        update_proxy_section(&mut existing, new_servers);
        assert_eq!(existing.servers.len(), 1);
        assert_eq!(existing.servers[0].server, "new.com");
    }
}
