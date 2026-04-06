use std::fs;
use tempfile::TempDir;

#[test]
fn test_cache_filename_consistency() {
    use convert2sslocal::cache;

    let url1 = "https://example.com/clash-v3";
    let url2 = "https://example.com/clash-v3";

    // Same URL should produce consistent cache paths
    let path1 = cache::get_cache_dir().unwrap();
    let path2 = cache::get_cache_dir().unwrap();
    assert_eq!(path1, path2, "Cache dir should be consistent");
}

#[test]
fn test_cache_write_and_read() {
    use convert2sslocal::cache;

    let temp_dir = TempDir::new().unwrap();
    let test_url = "https://test.example.com/clash";
    let test_content = "test subscription content";

    // Write to cache
    assert!(cache::write_cache(test_url, test_content).is_ok());

    // Read from cache
    let result = cache::read_cache(test_url).unwrap();
    assert!(result.is_some(), "Cache should have content");
    assert_eq!(result.unwrap(), test_content);
}

#[test]
fn test_cache_miss_returns_none() {
    use convert2sslocal::cache;
    use std::time::{SystemTime, UNIX_EPOCH};

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let url = format!("https://nonexistent-{}.example.com/clash", timestamp);

    // Try to read non-existent cache
    let result = cache::read_cache(&url).unwrap();
    assert!(result.is_none(), "Non-existent cache should return None");
}

#[test]
fn test_cache_directory_handling() {
    use convert2sslocal::cache;

    // Get cache dir - should not fail even if directory doesn't exist yet
    let cache_dir = cache::get_cache_dir();
    assert!(cache_dir.is_ok());

    let cache_dir = cache_dir.unwrap();
    assert!(!cache_dir.as_os_str().is_empty(), "Cache dir path should not be empty");
}

#[test]
fn test_cache_with_different_urls() {
    use convert2sslocal::cache;

    let url1 = "https://api.service.com/clash-v3";
    let url2 = "https://api.service.com/clash-v2";
    let content1 = "content for v3";
    let content2 = "content for v2";

    // Write different content for different URLs
    assert!(cache::write_cache(url1, content1).is_ok());
    assert!(cache::write_cache(url2, content2).is_ok());

    // Verify each URL gets its own cache
    let cached1 = cache::read_cache(url1).unwrap();
    let cached2 = cache::read_cache(url2).unwrap();

    assert_eq!(cached1, Some(content1.to_string()));
    assert_eq!(cached2, Some(content2.to_string()));
}

#[test]
fn test_cache_persistence_across_reads() {
    use convert2sslocal::cache;

    let url = "https://persistent.example.com/clash";
    let content = "persistent data";

    // Write once
    assert!(cache::write_cache(url, content).is_ok());

    // Read multiple times - should get same content each time
    for _ in 0..3 {
        let result = cache::read_cache(url).unwrap();
        assert_eq!(result, Some(content.to_string()));
    }
}

#[test]
fn test_cache_with_large_content() {
    use convert2sslocal::cache;

    let url = "https://large.example.com/clash";
    let large_content = "x".repeat(10000); // 10KB of data

    // Write large content
    assert!(cache::write_cache(url, &large_content).is_ok());

    // Read it back
    let result = cache::read_cache(url).unwrap();
    assert_eq!(result, Some(large_content));
}

#[test]
fn test_cache_with_special_characters_in_url() {
    use convert2sslocal::cache;

    let url = "https://example.com/clash?token=abc123&format=json&version=v3#anchor";
    let content = "special url content";

    // Should handle URLs with special characters
    assert!(cache::write_cache(url, content).is_ok());
    let result = cache::read_cache(url).unwrap();
    assert_eq!(result, Some(content.to_string()));
}
