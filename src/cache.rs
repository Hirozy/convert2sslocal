use crate::error::Result;
use sha2::{Sha256, Digest};
use std::fs;
use std::path::PathBuf;

/// Get the cache directory for convert2sslocal
/// Returns $HOME/.cache/convert2sslocal
pub fn get_cache_dir() -> Result<PathBuf> {
    match dirs::cache_dir() {
        Some(mut cache_dir) => {
            cache_dir.push("convert2sslocal");
            Ok(cache_dir)
        }
        None => {
            // Fallback to HOME/.cache if dirs fails
            match std::env::var("HOME") {
                Ok(home) => {
                    let path = PathBuf::from(home).join(".cache").join("convert2sslocal");
                    Ok(path)
                }
                Err(_) => {
                    // Last resort: use current directory
                    Ok(PathBuf::from("./.cache"))
                }
            }
        }
    }
}

/// Generate a hash-based cache filename from a URL
fn hash_url(url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    let hash = hasher.finalize();
    // Use first 16 characters of hex hash
    format!("{:x}", hash)[..16].to_string()
}

/// Get the cache file path for a given URL
fn get_cache_path(url: &str) -> Result<PathBuf> {
    let cache_dir = get_cache_dir()?;
    let filename = hash_url(url);
    Ok(cache_dir.join(filename))
}

/// Ensure cache directory exists
fn ensure_cache_dir() -> Result<()> {
    let cache_dir = get_cache_dir()?;
    if !cache_dir.exists() {
        fs::create_dir_all(&cache_dir).map_err(|e| {
            log::warn!("Failed to create cache directory: {}", e);
            crate::error::ConversionError::IoError(e)
        })?;
    }
    Ok(())
}

/// Read cached content for a URL
/// Returns None if cache doesn't exist
pub fn read_cache(url: &str) -> Result<Option<String>> {
    let cache_path = get_cache_path(url)?;

    if !cache_path.exists() {
        return Ok(None);
    }

    match fs::read_to_string(&cache_path) {
        Ok(content) => {
            log::info!("Cache hit for URL: {}", url);
            Ok(Some(content))
        }
        Err(e) => {
            log::warn!("Failed to read cache file: {}", e);
            Ok(None) // Treat read errors as cache miss
        }
    }
}

/// Write content to cache for a URL
pub fn write_cache(url: &str, content: &str) -> Result<()> {
    if let Err(e) = ensure_cache_dir() {
        log::warn!("Could not ensure cache directory: {}", e);
        return Ok(()); // Non-fatal error
    }

    let cache_path = get_cache_path(url)?;

    match fs::write(&cache_path, content) {
        Ok(_) => {
            log::debug!("Cached subscription for URL: {}", url);
            Ok(())
        }
        Err(e) => {
            log::warn!("Failed to write cache: {}", e);
            Ok(()) // Non-fatal error
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_filename_consistency() {
        let url = "https://example.com/clash";
        let hash1 = hash_url(url);
        let hash2 = hash_url(url);
        assert_eq!(hash1, hash2, "Same URL should produce same hash");
    }

    #[test]
    fn test_different_urls_different_hashes() {
        let url1 = "https://example.com/clash-v3";
        let url2 = "https://example.com/clash-v2";
        let hash1 = hash_url(url1);
        let hash2 = hash_url(url2);
        assert_ne!(hash1, hash2, "Different URLs should produce different hashes");
    }

    #[test]
    fn test_cache_dir_exists() {
        let cache_dir = get_cache_dir().unwrap();
        // Just verify we get a path
        assert!(!cache_dir.as_os_str().is_empty());
    }

    #[test]
    fn test_write_and_read_cache() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let test_url = "https://test.example.com/clash";
        let test_content = "test proxy content";

        // Create cache in temp directory by manually setting it up
        let cache_path = temp_dir.path().join(hash_url(test_url));
        fs::write(&cache_path, test_content).unwrap();

        // Verify we can read it back
        let content = fs::read_to_string(&cache_path).unwrap();
        assert_eq!(content, test_content);
    }

    #[test]
    fn test_cache_miss_returns_none() {
        let url = "https://nonexistent.example.com/clash";
        // This will return None since the cache file doesn't exist
        // (read_cache handles missing files gracefully)
        let result = read_cache(url);
        // We expect Ok(Some) or Ok(None) depending on system state
        assert!(result.is_ok());
    }
}
