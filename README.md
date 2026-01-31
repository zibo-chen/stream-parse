# Stream Parse

A high-performance Rust library for parsing streaming data with support for multiple formats (CSV, JSON, TOML, YAML, TOON) and strong type safety.

## Overview

Stream Parse enables you to parse data streams in real-time, extracting structured segments as they arrive. It's particularly useful for:

- LLM streaming output processing
- Real-time data pipeline processing
- Parsing mixed-format data streams
- Building responsive applications that process data progressively

## Features

- **Multiple Format Support**: CSV, JSON, TOML, YAML, and TOON
- **Strong Type Safety**: Leverage Rust's type system with serde integration
- **Streaming Processing**: Parse data as it arrives, not all at once
- **Flexible Configuration**: Customize parsing behavior with schema builders
- **Event-Driven**: Process segments as they complete with async/await

## Installation

Since this library is not yet on crates.io, install from the GitHub repository by adding the following to your `Cargo.toml`:

```toml
[dependencies]
stream_parse = { git = "https://github.com/zibo-chen/stream-parse" }
```

## Quick Start

### Running the Example

The library includes a comprehensive LLM streaming example that demonstrates parsing multiple data formats:

```bash
# Quick demo (default speed)
cargo run --example llm_streaming

# Slower speed for observation (10 chars/second)
cargo run --example llm_streaming -- 10

# Moderate speed (100 chars/second)
cargo run --example llm_streaming -- 100
```

### Basic Usage

```rust
use stream_parse::{create_parser, ParseSchemaBuilder, ParseEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Define your parsing schema
    let schema = ParseSchemaBuilder::new()
        .add_json("my_json", true)
        .add_csv("my_csv", vec![/* column definitions */], true)
        .strict_mode(false)
        .build();

    // Create parser and event channel
    let (parser, mut events) = create_parser(schema).await;

    // Spawn parsing task
    let parse_handle = tokio::spawn(async move {
        parser.parse(reader).await
    });

    // Process events as they arrive
    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed { segment, .. } => {
                // Handle parsed segment
                println!("Parsed: {:?}", segment);
            }
            ParseEvent::ParseError { segment_name, error, .. } => {
                eprintln!("Error in {}: {}", segment_name, error);
            }
            ParseEvent::Complete { result } => {
                println!("Parsing complete!");
                break;
            }
        }
    }

    Ok(())
}
```

## Advanced Usage

For more complex scenarios including strong type parsing, custom configuration, and error handling, refer to the comprehensive example in `examples/llm_streaming.rs`.

## License

This project is licensed under the MIT License.