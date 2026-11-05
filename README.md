# Pete

Pete is a harness for local LLMs.

## Features

- Connects only to a local LLM (`127.0.0.1` / `localhost` / `::1`)
- Stores conversation history in local SQLite

## Requirements

- Rust (edition 2024)
- An OpenAI-compatible local LLM server with tool calling

## Quick Start

```sh
cargo run -p pete-cli -- --model <model-name> --url http://localhost:<port>
```
