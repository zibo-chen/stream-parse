use std::io::Cursor;
/// 集成测试
use stream_parse::{create_parser, ColumnDef, DataType, ParseEvent, ParseSchemaBuilder};

#[tokio::test]
async fn test_complete_workflow() {
    let schema = ParseSchemaBuilder::new()
        .add_json("config", true)
        .add_csv(
            "users",
            vec![
                ColumnDef::new("name", DataType::String),
                ColumnDef::new("age", DataType::Number),
            ],
            true,
        )
        .build();

    let input = r#"```json
{"version": "1.0"}
```

```csv
name,age
Alice,30
Bob,25
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    let mut segment_count = 0;
    let mut has_json = false;
    let mut has_csv = false;

    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed { segment, .. } => {
                segment_count += 1;
                match segment {
                    stream_parse::ParsedSegment::Json { name, .. } => {
                        assert_eq!(name, "config");
                        has_json = true;
                    }
                    stream_parse::ParsedSegment::Csv { name, rows, .. } => {
                        assert_eq!(name, "users");
                        assert_eq!(rows.len(), 2);
                        has_csv = true;
                    }
                    _ => {}
                }
            }
            ParseEvent::Complete { result } => {
                assert_eq!(result.stats.total_segments, 2);
                break;
            }
            _ => {}
        }
    }

    let _ = parse_task.await;
    assert_eq!(segment_count, 2);
    assert!(has_json);
    assert!(has_csv);
}

#[tokio::test]
async fn test_optional_segments() {
    let schema = ParseSchemaBuilder::new()
        .add_json("required", true)
        .add_text("optional", false)
        .build();

    let input = r#"```json
{"key": "value"}
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.segments.len(), 1);
}

#[tokio::test]
async fn test_all_formats() {
    let schema = ParseSchemaBuilder::new()
        .add_json("json_data", true)
        .add_csv("csv_data", vec![], true)
        .add_toml("toml_data", true)
        .add_text("text_data", true)
        .build();

    let input = r#"```json
{"test": "json"}
```

```csv
col1,col2
val1,val2
```

```toml
key = "value"
```

```text
Plain text content
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    let mut formats = vec![];

    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed { segment, .. } => {
                formats.push(segment.format_type());
            }
            ParseEvent::Complete { .. } => {
                break;
            }
            _ => {}
        }
    }

    let _ = parse_task.await;

    assert_eq!(formats.len(), 4);
    assert_eq!(formats[0].as_str(), "json");
    assert_eq!(formats[1].as_str(), "csv");
    assert_eq!(formats[2].as_str(), "toml");
    assert_eq!(formats[3].as_str(), "text");
}

#[tokio::test]
async fn test_empty_blocks() {
    let schema = ParseSchemaBuilder::new()
        .add_json("empty_json", true)
        .add_csv("empty_csv", vec![], true)
        .build();

    let input = r#"```json

```

```csv

```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.segments.len(), 2);
}

#[tokio::test]
async fn test_stats() {
    let schema = ParseSchemaBuilder::new().add_json("data", true).build();

    let input = r#"```json
{"key": "value"}
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.stats.total_segments, 1);
    assert!(result.stats.total_bytes > 0);
}

#[tokio::test]
async fn test_csv_with_data() {
    let schema = ParseSchemaBuilder::new()
        .add_csv(
            "products",
            vec![
                ColumnDef::new("id", DataType::Number),
                ColumnDef::new("name", DataType::String),
                ColumnDef::new("price", DataType::Number),
            ],
            true,
        )
        .build();

    let input = r#"```csv
id,name,price
1,Apple,10.5
2,Banana,5.2
3,Orange,8.0
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    let mut csv_data = None;

    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed {
                segment: stream_parse::ParsedSegment::Csv { rows, .. },
                ..
            } => {
                csv_data = Some(rows);
            }
            ParseEvent::Complete { .. } => {
                break;
            }
            _ => {}
        }
    }

    let _ = parse_task.await;
    let data = csv_data.unwrap();
    assert_eq!(data.len(), 3);
    assert_eq!(data[0][0], "1");
    assert_eq!(data[0][1], "Apple");
}

#[tokio::test]
async fn test_large_content() {
    let schema = ParseSchemaBuilder::new()
        .add_text("large_text", true)
        .max_block_size(100 * 1024) // 100KB
        .build();

    let large_content = "x".repeat(50000);
    let input = format!("```text\n{}\n```", large_content);
    let input_bytes = input.into_bytes();

    let cursor = Cursor::new(input_bytes);
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.segments.len(), 1);
}

#[tokio::test]
async fn test_json_arrays() {
    let schema = ParseSchemaBuilder::new()
        .add_json("array_data", true)
        .build();

    let input = r#"```json
[{"id": 1}, {"id": 2}, {"id": 3}]
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    let mut json_value = None;

    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed {
                segment: stream_parse::ParsedSegment::Json { value, .. },
                ..
            } => {
                json_value = Some(value);
            }
            ParseEvent::Complete { .. } => {
                break;
            }
            _ => {}
        }
    }

    let _ = parse_task.await;
    let value = json_value.unwrap();
    assert!(value.is_array());
    assert_eq!(value.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn test_toml_tables() {
    let schema = ParseSchemaBuilder::new().add_toml("config", true).build();

    let input = r#"```toml
[server]
host = "localhost"
port = 8080

[database]
url = "postgresql://db"
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.segments.len(), 1);
}

#[tokio::test]
async fn test_mixed_whitespace() {
    let schema = ParseSchemaBuilder::new()
        .add_json("whitespace", true)
        .build();

    let input = r#"  ```json  
   { "key"  :   "value"  }   
  ```  "#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    while let Some(event) = events.recv().await {
        if let ParseEvent::Complete { .. } = event {
            break;
        }
    }

    let result = parse_task.await.unwrap().unwrap();
    assert_eq!(result.segments.len(), 1);
}
