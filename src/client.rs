use crate::error::{ConversionError, Result};
use reqwest::Client;

pub async fn fetch_subscription(url: &str) -> Result<String> {
    let client = Client::new();

    let response = client
        .get(url)
        .header("User-Agent", "convert2sslocal/0.1.0")
        .send()
        .await
        .map_err(|e| ConversionError::FetchError(format!("Failed to fetch subscription: {}", e)))?;

    if !response.status().is_success() {
        return Err(ConversionError::FetchError(format!(
            "HTTP error: {}",
            response.status()
        )));
    }

    response
        .text()
        .await
        .map_err(|e| ConversionError::FetchError(format!("Failed to read response body: {}", e)))
}
