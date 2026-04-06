use std::fs;
use tempfile::TempDir;

#[test]
fn test_input_option_preserves_settings() {
    use convert2sslocal::{
        converter::convert_to_shadowsocks,
        parser::parse_clash,
        config::{load_config, save_config, update_proxy_section},
    };

    // Create temp directory
    let temp_dir = TempDir::new().unwrap();

    // Create input (base) config with custom settings
    let input_path = temp_dir.path().join("input.yaml");
    let input_content = r#"servers:
  - server: old-server.com
    server_port: 8388
    password: oldpass
    method: aes-256-gcm
    remarks: Old-Proxy

local_port: 1080
local_address: 127.0.0.1
timeout: 300
dns: 8.8.8.8,8.8.4.4
"#;
    fs::write(&input_path, input_content).unwrap();

    // Parse Clash data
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
        }
    ]"#;

    let proxies = parse_clash(clash_data).unwrap();
    let ss_config = convert_to_shadowsocks(proxies).unwrap();

    // Simulate the --input logic
    let mut final_config = load_config(&input_path).unwrap();
    update_proxy_section(&mut final_config, ss_config.servers);

    // Save output
    let output_path = temp_dir.path().join("output.yaml");
    save_config(&output_path, &final_config).unwrap();

    // Verify
    let output_content = fs::read_to_string(&output_path).unwrap();

    // Check that servers are updated
    assert!(output_content.contains("us1.example.com"), "Should have new US server");
    assert!(output_content.contains("uk1.example.com"), "Should have new UK server");
    assert!(!output_content.contains("old-server.com"), "Should not have old server");

    println!("Output config:\n{}", output_content);

    // Check that original settings are preserved
    assert!(output_content.contains("local_port: 1080"), "Should preserve local_port");
    assert!(output_content.contains("local_address: 127.0.0.1"), "Should preserve local_address");
    assert!(output_content.contains("timeout: 300"), "Should preserve timeout");
    assert!(output_content.contains("dns:"), "Should preserve DNS");
    assert!(output_content.contains("8.8.8.8"), "Should preserve DNS value");
}

#[test]
fn test_input_option_with_filtered_proxies() {
    use convert2sslocal::{
        converter::convert_to_shadowsocks,
        parser::parse_clash,
        filter::filter_proxies,
        config::{load_config, save_config, update_proxy_section},
    };

    let temp_dir = TempDir::new().unwrap();

    // Create input config
    let input_path = temp_dir.path().join("input.yaml");
    let input_content = r#"servers: []
local_port: 1080
"#;
    fs::write(&input_path, input_content).unwrap();

    // Parse Clash data with multiple regions
    let clash_data = r#"[
        {"name": "US-Server-1", "type": "ss", "server": "us1.com", "port": 8388, "password": "p1", "method": "aes-256-gcm"},
        {"name": "US-Server-2", "type": "ss", "server": "us2.com", "port": 8388, "password": "p2", "method": "aes-256-gcm"},
        {"name": "JP-Server-1", "type": "ss", "server": "jp1.com", "port": 8388, "password": "p3", "method": "aes-256-gcm"}
    ]"#;

    let mut proxies = parse_clash(clash_data).unwrap();

    // Filter for US servers only
    proxies = filter_proxies(proxies, "US").unwrap();
    assert_eq!(proxies.len(), 2, "Should filter to 2 US servers");

    let ss_config = convert_to_shadowsocks(proxies).unwrap();

    // Use input config as base
    let mut final_config = load_config(&input_path).unwrap();
    update_proxy_section(&mut final_config, ss_config.servers);

    // Save output
    let output_path = temp_dir.path().join("output.yaml");
    save_config(&output_path, &final_config).unwrap();

    let output_content = fs::read_to_string(&output_path).unwrap();

    // Check filtered results
    assert!(output_content.contains("us1.com"), "Should include US-Server-1");
    assert!(output_content.contains("us2.com"), "Should include US-Server-2");
    assert!(!output_content.contains("jp1.com"), "Should not include JP server");

    // Check local config preserved
    assert!(output_content.contains("local_port: 1080"), "Should preserve local_port");
}

#[test]
fn test_output_replaces_only_proxy_section() {
    use convert2sslocal::{
        converter::convert_to_shadowsocks,
        parser::parse_clash,
        config::{load_config, save_config, update_proxy_section},
    };

    let temp_dir = TempDir::new().unwrap();

    // Create input with many settings
    let input_path = temp_dir.path().join("input.yaml");
    let input_content = r#"servers:
  - server: placeholder
    server_port: 9999
    password: temp
    method: aes-256-gcm

local_port: 9090
local_address: 0.0.0.0
timeout: 600
dns: 1.1.1.1,1.0.0.1
"#;
    fs::write(&input_path, input_content).unwrap();

    let clash_data = r#"[
        {"name": "new-server", "type": "ss", "server": "new.com", "port": 8388, "password": "new", "method": "aes-256-gcm"}
    ]"#;

    let proxies = parse_clash(clash_data).unwrap();
    let ss_config = convert_to_shadowsocks(proxies).unwrap();

    let mut final_config = load_config(&input_path).unwrap();
    update_proxy_section(&mut final_config, ss_config.servers);

    let output_path = temp_dir.path().join("output.yaml");
    save_config(&output_path, &final_config).unwrap();

    let output_content = fs::read_to_string(&output_path).unwrap();

    // Old server should be gone
    assert!(!output_content.contains("placeholder"), "Should replace old server");
    assert!(!output_content.contains("9999"), "Should replace old port");

    // New server should be there
    assert!(output_content.contains("new.com"), "Should have new server");

    // All other settings should be preserved
    assert!(output_content.contains("local_port: 9090"), "Should preserve local_port");
    assert!(output_content.contains("local_address: 0.0.0.0"), "Should preserve local_address");
    assert!(output_content.contains("timeout: 600"), "Should preserve timeout");
    assert!(output_content.contains("dns:"), "Should preserve DNS");
    assert!(output_content.contains("1.1.1.1"), "Should preserve DNS value");
}
