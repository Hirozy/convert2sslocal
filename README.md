# convert2sslocal

Convert Clash proxy subscriptions to Shadowsocks Rust YAML configuration format.

## Features

- Convert Clash subscription format to Shadowsocks Rust JSON-equivalent YAML
- Filter proxies by keyword or regex pattern
- Update existing configurations (replace proxy blocks only)
- Fetch subscriptions from URLs
- Support for SS and SSR proxy types
- **Smart caching:** Automatically cache subscriptions to avoid repeated downloads
- **Force refresh:** Use `--force` flag to bypass cache and re-fetch

## Installation

```bash
cargo build --release
./target/release/convert2sslocal --help
```

## Usage

### Basic Conversion

Convert a Clash subscription to Shadowsocks format:

```bash
convert2sslocal \
  --url https://example.com/clash-subscription \
  --output config.yaml
```

### Preserve Existing Settings (with --input)

Use an existing configuration file as base and replace only the proxy list:

```bash
convert2sslocal \
  --url https://example.com/clash-subscription \
  --input existing-config.yaml \
  --output config.yaml
```

This preserves all settings from `existing-config.yaml` (local_port, dns, timeout, etc.) while replacing only the proxy list.

### Filter Proxies

Include only servers matching a pattern:

```bash
# Filter for US servers
convert2sslocal \
  --url https://example.com/clash-subscription \
  --input existing-config.yaml \
  --output config.yaml \
  --filter "US|USA"

# Use regex patterns
convert2sslocal \
  --url https://example.com/clash-subscription \
  --output config.yaml \
  --filter "^(US|UK|JP)-.*"
```

### Smart Caching

Subscriptions are automatically cached to `$HOME/.cache/convert2sslocal/` to avoid repeated downloads. The cache is transparent and automatic:

```bash
# First run - fetches from network
convert2sslocal --url https://example.com/clash --output config.yaml

# Second run - uses cached content (instant)
convert2sslocal --url https://example.com/clash --output config.yaml

# Force re-fetch from network, bypass cache
convert2sslocal --url https://example.com/clash --output config.yaml --force
```

**Cache Details:**
- Location: `~/.cache/convert2sslocal/`
- Cache key: SHA256 hash of the subscription URL
- Automatic cleanup: Manual deletion is optional
- All URLs are cached separately

### Update Existing Configuration (Legacy)

**Note:** The `--update-existing` flag is deprecated. Use `--input` instead for clearer intent:

```bash
# Old way (still supported):
convert2sslocal \
  --url https://example.com/clash-subscription \
  --output config.yaml \
  --update-existing

# New way (recommended):
convert2sslocal \
  --url https://example.com/clash-subscription \
  --input config.yaml \
  --output config.yaml
```

## Input Format

The tool accepts Clash subscriptions in either JSON or YAML format:

```json
[
  {
    "name": "US-Server-1",
    "type": "ss",
    "server": "example.com",
    "port": 8388,
    "password": "password123",
    "method": "aes-256-gcm"
  },
  {
    "name": "UK-Server-1",
    "type": "ssr",
    "server": "example.com",
    "port": 8389,
    "password": "password456",
    "method": "aes-256-cbc"
  }
]
```

## Output Format

Generates Shadowsocks Rust compatible YAML:

```yaml
servers:
  - server: example.com
    server_port: 8388
    password: password123
    method: aes-256-gcm
    remarks: US-Server-1
  - server: example.com
    server_port: 8389
    password: password456
    method: aes-256-cbc
    remarks: UK-Server-1
```

## Commands Reference

```
USAGE:
    convert2sslocal [FLAGS] [OPTIONS] --output <output> --url <url>

FLAGS:
        --force              Force re-fetch from URL, bypass cache
    -h, --help               Prints help information
        --update-existing    Deprecated: Use --input instead. Update existing config file instead of replacing it
    -V, --version            Prints version information

OPTIONS:
    -f, --filter <filter>    Regex pattern to filter proxies by name
    -i, --input <input>      Input YAML configuration file to read as base (preserve non-proxy settings)
    -o, --output <output>    Output YAML configuration file path
    -u, --url <url>          Clash subscription URL
```

## Examples

### Scenario 1: First-time Setup

Create a new Shadowsocks configuration from a Clash subscription:

```bash
convert2sslocal \
  --url https://api.service.com/clash-v3 \
  --output ~/.config/shadowsocks/config.yaml
```

### Scenario 2: Update Existing Config with Settings Preserved

Keep your local Shadowsocks settings (ports, DNS, timeouts) while updating only the proxy list:

```bash
convert2sslocal \
  --url https://api.service.com/clash-v3 \
  --input ~/.config/shadowsocks/config.yaml \
  --output ~/.config/shadowsocks/config.yaml
```

This reads the existing `config.yaml`, replaces only the `servers` section with new proxies, and writes it back while preserving:
- `local_port` and `local_address`
- DNS settings
- Timeout configuration
- Any other custom settings

### Scenario 3: Selective Regional Proxies with Preserved Settings

Import only specific regions while keeping existing configuration:

```bash
# Import only Asian servers, preserve existing settings
convert2sslocal \
  --url https://api.service.com/clash-v3 \
  --input current-config.yaml \
  --output current-config.yaml \
  --filter "SG|HK|TW|JP|KR"
```

## Testing

Run all tests:

```bash
cargo test
```

Run integration tests:

```bash
cargo test --test integration_test
```

Run with verbose output:

```bash
cargo test -- --nocapture
```

## Building

Debug build:

```bash
cargo build
```

Release build (optimized):

```bash
cargo build --release
```

Check code without building:

```bash
cargo check
```

## Project Structure

```
src/
├── main.rs              # CLI entry point
├── lib.rs               # Public API
├── models/
│   ├── clash.rs         # Clash format definitions
│   └── shadowsocks.rs   # Shadowsocks format definitions
├── client.rs            # HTTP subscription fetching
├── parser.rs            # Clash format parsing
├── converter.rs         # Format conversion logic
├── filter.rs            # Proxy filtering
├── config.rs            # YAML file I/O
└── error.rs             # Error types
```

## Notes

- The tool preserves all fields from the Clash proxy definition when possible
- Default encryption method is `aes-256-gcm` if not specified
- When using `--update-existing`, only the `servers` section is replaced; other settings (local_port, dns, etc.) are preserved
- Unsupported proxy types are logged as warnings and skipped
