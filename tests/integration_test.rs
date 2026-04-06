use std::fs;
use tempfile::TempDir;

#[test]
fn test_end_to_end_conversion() {
    use convert2sslocal::{
        converter::convert_to_shadowsocks,
        parser::parse_clash,
        filter::filter_proxies,
        config::save_config,
    };

    // Sample Clash JSON subscription
    let clash_data = r#"[
        {
            "name": "US-Server-1",
            "type": "ss",
            "server": "us1.example.com",
            "port": 8388,
            "password": "pass123",
            "method": "aes-256-gcm"
        },
        {
            "name": "UK-Server-1",
            "type": "ss",
            "server": "uk1.example.com",
            "port": 8388,
            "password": "pass456",
            "method": "aes-256-gcm"
        },
        {
            "name": "JP-Server-1",
            "type": "ss",
            "server": "jp1.example.com",
            "port": 8388,
            "password": "pass789",
            "method": "aes-256-gcm"
        }
    ]"#;

    // Parse proxies
    let proxies = parse_clash(clash_data).expect("Failed to parse clash data");
    assert_eq!(proxies.len(), 3);

    // Filter for US servers only
    let filtered = filter_proxies(proxies.clone(), "US").expect("Failed to filter");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "US-Server-1");

    // Convert all to Shadowsocks format
    let config = convert_to_shadowsocks(proxies).expect("Failed to convert");
    assert_eq!(config.servers.len(), 3);
    assert_eq!(config.servers[0].server, "us1.example.com");
    assert_eq!(config.servers[0].remarks, Some("US-Server-1".to_string()));

    // Save to file
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let config_path = temp_dir.path().join("test_config.yaml");

    save_config(&config_path, &config).expect("Failed to save config");
    assert!(config_path.exists());

    // Verify written content
    let content = fs::read_to_string(&config_path).expect("Failed to read config");
    assert!(content.contains("us1.example.com"));
    assert!(content.contains("UK-Server-1"));
    assert!(content.contains("aes-256-gcm"));
}

#[test]
fn test_filter_patterns() {
    use convert2sslocal::{
        parser::parse_clash,
        filter::filter_proxies,
    };

    let clash_data = r#"[
        {"name": "server-101", "type": "ss", "server": "ex.com", "port": 8388},
        {"name": "server-202", "type": "ss", "server": "ex.com", "port": 8388},
        {"name": "other-node", "type": "ss", "server": "ex.com", "port": 8388}
    ]"#;

    let proxies = parse_clash(clash_data).unwrap();

    // Test regex pattern
    let filtered = filter_proxies(proxies, r"server-\d{3}").unwrap();
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_yaml_output_structure() {
    use convert2sslocal::{
        converter::convert_to_shadowsocks,
        parser::parse_clash,
        config::save_config,
    };

    let clash_data = r#"[
        {
            "name": "test-proxy",
            "type": "ss",
            "server": "example.com",
            "port": 9000,
            "password": "testpass",
            "method": "chacha20-poly1305"
        }
    ]"#;

    let proxies = parse_clash(clash_data).unwrap();
    let config = convert_to_shadowsocks(proxies).unwrap();

    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("output.yaml");
    save_config(&config_path, &config).unwrap();

    let yaml_content = std::fs::read_to_string(&config_path).unwrap();

    // Verify YAML structure
    assert!(yaml_content.contains("servers:"));
    assert!(yaml_content.contains("server: example.com"));
    assert!(yaml_content.contains("server_port: 9000"));
    assert!(yaml_content.contains("password: testpass"));
    assert!(yaml_content.contains("method: chacha20-poly1305"));
    assert!(yaml_content.contains("remarks: test-proxy"));
}
