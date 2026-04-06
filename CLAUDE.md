# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述 (Project Overview)

本项目目的是通过便捷的命令行操作转换 shadowsocks 订阅格式。

A CLI tool for converting Clash format subscriptions to Shadowsocks Rust configuration format with smart caching and configuration preservation.

## 项目技术栈 (Tech Stack)

使用 Rust 语言实现
- **Language:** Rust (Edition 2021)
- **Input Format:** JSON/YAML Clash subscriptions
- **Output Format:** YAML (Shadowsocks Rust compatible)
- **Key Dependencies:**
  - `structopt` - CLI argument parsing
  - `reqwest` - Async HTTP client
  - `tokio` - Async runtime
  - `serde_yaml` / `serde_json` - YAML/JSON parsing
  - `sha2` - SHA256 hashing for cache keys
  - `regex` - Pattern matching for filtering

## 项目功能 (Features)

### Core Conversion
1. Convert Clash format subscriptions to Shadowsocks Rust YAML format
2. Parse both JSON and YAML Clash subscription formats
3. Output configurations compatible with Shadowsocks Rust requirements
4. Support for SS and SSR proxy types

### Configuration Management
5. Load existing config file with `--input` flag
6. Update ONLY the servers section while preserving all other settings
7. Preserve comments, formatting, field order in input files
8. In-place updates (input file = output file)

### Smart Filtering & Caching
9. Filter proxies by keywords/regex patterns matching proxy names
10. **Smart Caching:** Automatically cache subscriptions in `$HOME/.cache/convert2sslocal/`
11. **Force Refresh:** Use `--force` flag to bypass cache and re-fetch
12. SHA256-based unique cache keys per URL

## CLI Interface

```bash
convert2sslocal [FLAGS] [OPTIONS] --url <url> --output <file>

FLAGS:
  --force              Force re-fetch from network, bypass cache
  --update-existing    Deprecated: Use --input instead
  -h, --help          Show help information
  -V, --version       Show version

OPTIONS:
  -u, --url <url>      Clash subscription URL (required)
  -o, --output <file>  Output YAML file path (required)
  -i, --input <file>   Input config to preserve non-servers settings
  -f, --filter <pat>   Regex pattern to filter proxies by name
```

## Common Commands

```bash
# Build debug version
cargo build

# Build optimized release binary
cargo build --release

# Run all tests (28 tests total)
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test file
cargo test --test integration_test
cargo test --test cache_test
cargo test --test input_option_test

# Format code
cargo fmt

# Lint with Clippy
cargo clippy

# Check code without building
cargo check

# Run the CLI
cargo run -- --url <url> --output config.yaml

# Run with filter and input file
cargo run -- --url <url> --input base.yaml --output config.yaml --filter "US"
```

## Architecture Overview

### Module Structure

```
src/
├── main.rs                # CLI entry point with argument parsing
├── lib.rs                 # Public API exports
├── models/
│   ├── clash.rs          # Clash subscription format definitions
│   └── shadowsocks.rs    # Shadowsocks YAML format definitions
├── client.rs             # HTTP client with cache integration
├── parser.rs             # Clash format JSON/YAML parsing
├── converter.rs          # Format conversion logic (Clash → Shadowsocks)
├── filter.rs             # Regex-based proxy filtering
├── config.rs             # YAML file I/O and server section updates
├── cache.rs              # Subscription caching system
└── error.rs              # Custom error types

tests/
├── integration_test.rs    # End-to-end conversion tests
├── input_option_test.rs   # Input file preservation tests
└── cache_test.rs          # Caching functionality tests
```

### Data Flow

1. **Fetch:** `client::fetch_subscription()` - Checks cache, fetches if needed, updates cache
2. **Parse:** `parser::parse_clash()` - Parses JSON/YAML Clash format
3. **Filter:** `filter::filter_proxies()` - Applies regex pattern filtering
4. **Convert:** `converter::convert_to_shadowsocks()` - Transforms to Shadowsocks format
5. **Update:** `config::update_servers_in_file()` - Updates only servers section in YAML
6. **Save:** `config::save_config()` - Writes final YAML configuration

### Key Functions

**Caching:**
- `cache::get_cache_dir()` - Returns `$HOME/.cache/convert2sslocal/`
- `cache::read_cache(url)` - Reads cached subscription
- `cache::write_cache(url, content)` - Writes subscription to cache

**Configuration:**
- `config::load_config(path)` - Loads YAML config
- `config::update_servers_in_file(input, output, servers)` - Smart update preserving non-servers
- `config::save_config(path, config)` - Saves YAML config

**Core Logic:**
- `parser::parse_clash(data)` - Parses Clash format (JSON/YAML)
- `converter::convert_to_shadowsocks(proxies)` - Converts to Shadowsocks format
- `filter::filter_proxies(proxies, pattern)` - Regex filtering

## Important Implementation Details

### DNS Field Format
- Stored as `Option<String>` (e.g., `"8.8.8.8,8.8.4.4"`)
- Not a sequence/array
- Comma-separated values in input YAML

### Input File Preservation
When using `--input` flag:
- **Preserved:** Comments, field order, whitespace, all non-servers fields
- **Updated:** Only the servers section replaced with new proxies
- **Method:** Manual YAML manipulation to preserve formatting

### Cache System
- **Location:** `$HOME/.cache/convert2sslocal/`
- **Key:** SHA256 hash of URL (first 16 chars)
- **Behavior:** Transparent, automatic, zero-configuration
- **Bypass:** Use `--force` flag

## Testing Strategy

### Test Coverage (28 tests total)
- **Unit Tests (14):** Parser, converter, filter, config, cache
- **Cache Tests (8):** Write/read, consistency, persistence, special characters
- **Input Tests (3):** Settings preservation, filtering, proxy-only replacement
- **Integration Tests (3):** E2E conversion, filter patterns, YAML output

### Running Tests
```bash
# All tests
cargo test

# Specific test category
cargo test --lib cache::tests::
cargo test --test cache_test
cargo test --test input_option_test

# With output
cargo test -- --nocapture --test-threads=1
```

## Performance Characteristics

- **Network fetch:** 500ms - 5s (URL dependent)
- **Cache hit:** 1-5ms (disk read)
- **Parsing:** 10-50ms (proxy count dependent)
- **Conversion:** 5-20ms
- **Total (cached):** 20-100ms
- **Total (first run):** 520ms - 5s

**Speed improvement with cache:** 10-50x faster

## Git Commit History

1. **79ffa5f** - Initial implementation
   - Core conversion engine
   - Clash → Shadowsocks format
   - Regex filtering
   - YAML I/O

2. **c964dae** - Add --input option
   - Read base configuration
   - Preserve non-proxy settings
   - Only replace servers section

3. **fd99415** - Add smart caching system
   - Automatic subscription caching
   - --force flag to bypass cache
   - SHA256-based cache keys

4. **c129a37** - Change DNS to string format
   - DNS: `Option<String>` instead of `Vec<String>`
   - Comma-separated values

5. **2820b4a** - Preserve non-servers configuration
   - Smart YAML manipulation
   - Only servers section updated
   - All other content preserved

## Key Architectural Decisions

1. **Async HTTP:** Using `tokio` + `reqwest` for non-blocking network I/O
2. **Format Flexibility:** Support both JSON and YAML Clash formats
3. **Smart Caching:** Transparent caching with SHA256 keys and optional bypass
4. **Preservation Logic:** Manual YAML manipulation for --input mode to preserve formatting
5. **Error Handling:** Graceful degradation (cache failures don't break tool)
