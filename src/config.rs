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
    // Remove leading --- separator if present
    let clean_yaml = if yaml.starts_with("---\n") {
        yaml[4..].to_string()
    } else {
        yaml
    };
    std::fs::write(path, clean_yaml)?;
    Ok(())
}

pub fn update_proxy_section(
    existing: &mut ShadowsocksConfig,
    new_servers: Vec<ShadowsocksServer>,
) {
    existing.servers = new_servers;
}

/// Update only the servers section in a YAML file while preserving all other content
pub fn update_servers_in_file(
    input_path: &Path,
    output_path: &Path,
    new_servers: Vec<ShadowsocksServer>,
) -> Result<()> {
    let original_content = std::fs::read_to_string(input_path)?;

    // Parse the original config to maintain structure
    let mut config: ShadowsocksConfig = serde_yaml::from_str(&original_content)?;

    // Update only the servers section
    config.servers = new_servers;

    // Generate new YAML for servers only
    let servers_yaml = serde_yaml::to_string(&config.servers)?;

    // Find and replace servers in the original content
    let updated_content = replace_servers_in_yaml(&original_content, &servers_yaml)?;

    std::fs::write(output_path, updated_content)?;
    Ok(())
}

/// Replace the servers section in YAML content while preserving everything else
fn replace_servers_in_yaml(original: &str, new_servers_yaml: &str) -> Result<String> {
    let lines: Vec<&str> = original.lines().collect();
    let mut result = String::new();
    let mut i = 0;

    // Remove leading --- from servers YAML if present
    let clean_servers_yaml = if new_servers_yaml.starts_with("---\n") {
        &new_servers_yaml[4..]
    } else {
        new_servers_yaml
    };

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();

        // Check if this is the start of servers section
        if trimmed.starts_with("servers:") {
            let base_indent = line.len() - trimmed.len();

            // Add the servers: line with proper indentation
            result.push_str(&" ".repeat(base_indent));
            result.push_str("servers:\n");

            // Parse new servers and write them with proper indentation
            for server_line in clean_servers_yaml.lines() {
                if !server_line.trim().is_empty() && !server_line.trim().starts_with("[]") {
                    // Skip the "servers:" line from the YAML output
                    if server_line.trim().starts_with("servers:") {
                        continue;
                    }

                    // Get the indentation from the generated YAML and replace it with base + proper indent
                    let server_trimmed = server_line.trim_start();
                    if server_trimmed.starts_with("- ") {
                        // List items get base_indent + 2
                        result.push_str(&" ".repeat(base_indent + 2));
                        result.push_str(server_trimmed);
                        result.push('\n');
                    } else if !server_trimmed.is_empty() {
                        // Nested fields get base_indent + 4 (inside list item)
                        result.push_str(&" ".repeat(base_indent + 4));
                        result.push_str(server_trimmed);
                        result.push('\n');
                    }
                }
            }

            // Skip old servers section
            i += 1;
            while i < lines.len() {
                let next_line = lines[i];
                let next_trimmed = next_line.trim_start();
                let next_indent = next_line.len() - next_trimmed.len();

                // If we find a line at same or lower indentation level that's not empty, we're done
                if !next_trimmed.is_empty() && next_indent <= base_indent && !next_trimmed.starts_with("-") {
                    break;
                }

                i += 1;
            }
            continue;
        }

        // Add other lines as-is
        result.push_str(line);
        result.push('\n');
        i += 1;
    }

    Ok(result)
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
