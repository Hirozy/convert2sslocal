use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClashProxy {
    pub name: String,
    #[serde(rename = "type")]
    pub proxy_type: String,
    pub server: String,
    pub port: u16,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub cipher: Option<String>,
    // For other proxy types
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ClashSubscription {
    List(Vec<ClashProxy>),
    Object { proxies: Vec<ClashProxy> },
}

impl ClashSubscription {
    pub fn get_proxies(self) -> Vec<ClashProxy> {
        match self {
            ClashSubscription::List(proxies) => proxies,
            ClashSubscription::Object { proxies } => proxies,
        }
    }
}
