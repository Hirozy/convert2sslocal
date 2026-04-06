use crate::error::Result;
use crate::models::clash::ClashProxy;
use crate::models::shadowsocks::{ShadowsocksConfig, ShadowsocksServer};

pub fn convert_to_shadowsocks(proxies: Vec<ClashProxy>) -> Result<ShadowsocksConfig> {
    let mut config = ShadowsocksConfig::new();

    for proxy in proxies {
        match proxy.proxy_type.as_str() {
            "ss" => {
                config.servers.push(convert_ss_proxy(&proxy)?);
            }
            "ssr" => {
                config.servers.push(convert_ssr_proxy(&proxy)?);
            }
            // Add other proxy types as needed
            _ => {
                log::warn!(
                    "Skipping unsupported proxy type '{}' for proxy '{}'",
                    proxy.proxy_type,
                    proxy.name
                );
            }
        }
    }

    Ok(config)
}

fn convert_ss_proxy(proxy: &ClashProxy) -> Result<ShadowsocksServer> {
    let password = proxy
        .password
        .clone()
        .unwrap_or_else(|| "".to_string());
    let method = proxy
        .method
        .clone()
        .or_else(|| proxy.cipher.clone())
        .unwrap_or_else(|| "aes-256-gcm".to_string());

    Ok(ShadowsocksServer {
        server: proxy.server.clone(),
        server_port: proxy.port,
        password,
        method,
        remarks: Some(proxy.name.clone()),
        timeout: None,
    })
}

fn convert_ssr_proxy(proxy: &ClashProxy) -> Result<ShadowsocksServer> {
    // SSR is similar to SS, with some extras
    convert_ss_proxy(proxy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_convert_ss_proxy() {
        let proxy = ClashProxy {
            name: "test-ss".to_string(),
            proxy_type: "ss".to_string(),
            server: "example.com".to_string(),
            port: 8388,
            password: Some("pass123".to_string()),
            method: Some("aes-256-gcm".to_string()),
            cipher: None,
            extra: HashMap::new(),
        };

        let config = convert_to_shadowsocks(vec![proxy]).unwrap();
        assert_eq!(config.servers.len(), 1);
        assert_eq!(config.servers[0].server, "example.com");
        assert_eq!(config.servers[0].server_port, 8388);
        assert_eq!(config.servers[0].password, "pass123");
    }
}
