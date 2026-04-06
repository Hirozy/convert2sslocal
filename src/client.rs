use crate::error::{ConversionError, Result};
use crate::cache;
use reqwest::Client;

pub async fn fetch_subscription(url: &str, force: bool) -> Result<String> {
    // Check cache if not forcing
    if !force {
        if let Ok(Some(cached)) = cache::read_cache(url) {
            log::info!("Using cached content for: {}", url);
            return Ok(cached);
        }
    }

    // Fetch from network
    log::info!("Fetching from network: {}", url);
    let content = fetch_from_network(url).await?;

    // Write to cache (best effort, don't fail if cache write fails)
    if let Err(e) = cache::write_cache(url, &content) {
        log::warn!("Failed to cache subscription: {}", e);
    }

    Ok(content)
}

async fn fetch_from_network(url: &str) -> Result<String> {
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
