use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShadowsocksConfig {
    #[serde(default)]
    pub servers: Vec<ShadowsocksServer>,
    #[serde(default)]
    pub local_port: Option<u16>,
    #[serde(default)]
    pub local_address: Option<String>,
    #[serde(default)]
    pub timeout: Option<u64>,
    #[serde(default)]
    pub dns: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShadowsocksServer {
    pub server: String,
    pub server_port: u16,
    pub password: String,
    pub method: String,
    #[serde(default)]
    pub remarks: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
}

impl ShadowsocksConfig {
    pub fn new() -> Self {
        Self {
            servers: Vec::new(),
            local_port: None,
            local_address: None,
            timeout: None,
            dns: None,
        }
    }
}

impl Default for ShadowsocksConfig {
    fn default() -> Self {
        Self::new()
    }
}
