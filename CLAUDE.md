# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述 (Project Overview)

本项目目的是通过便捷的命令行操作转换 shadowsocks 订阅格式。

A CLI tool for converting Clash format subscriptions to Shadowsocks Rust configuration format.

## 项目技术栈 (Tech Stack)

使用 Rust 语言实现
- **Language:** Rust
- **Configuration Formats:** YAML (input), JSON-equivalent YAML (output)

## 项目功能 (Features)

1. Convert Clash format subscriptions to Shadowsocks Rust JSON-equivalent YAML format
2. Output configurations compatible with Shadowsocks Rust's configuration requirements
3. Update existing YAML configurations by replacing only proxy address blocks
4. Filter proxies by keywords/regex patterns matching Clash subscription line names
5. Fetch Clash proxy configurations from URLs or read URLs from files

## Common Commands

```bash
# Build the project
cargo build

# Build release binary
cargo build --release

# Run tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Format code
cargo fmt

# Lint with Clippy
cargo clippy

# Check code without building
cargo check

# Run the CLI
cargo run -- [ARGS]
```

## Architecture Overview

The project has these logical components:

- **Input Handling:** Fetch/parse Clash format subscriptions from URLs or files
- **Filtering:** Apply keyword and regex-based filtering to proxy list
- **Conversion:** Transform Clash proxy format to Shadowsocks Rust configuration
- **Output:**
  - Generate new YAML configurations
  - Update existing YAML files with new proxy data
- **CLI Interface:** Command-line argument parsing and orchestration

Key entry point will be `src/main.rs`. Configuration parsing and format conversion logic should be modular to allow testing and reuse.
