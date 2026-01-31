use stream_parse::{ParseSchemaBuilder, ParseEvent, create_parser, ColumnDef, DataType};
use std::io::Cursor;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 定义解析模式
    let schema = ParseSchemaBuilder::new()
        .add_csv(
            "user_data",
            vec![
                ColumnDef::new("name", DataType::String),
                ColumnDef::new("age", DataType::Number),
            ],
            true,
        )
        .add_json("summary", true)
        .strict_mode(true)
        .build();

    // 示例输入
    let input = r#"```csv
name,age
Alice,30
Bob,25
```

```json
{"total": 2, "avg_age": 27.5}
```"#;

    let cursor = Cursor::new(input.as_bytes());
    let (parser, mut events) = create_parser(schema).await;

    // 启动解析任务
    let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

    // 处理事件
    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed {
                segment,
                index,
                total,
            } => {
                println!("✓ 解析完成段落 {}/{}: {}", index + 1, total, segment.name());
            }

            ParseEvent::ParseError {
                segment_name,
                error,
                ..
            } => {
                eprintln!("✗ 解析错误 ({}): {}", segment_name, error);
            }

            ParseEvent::Complete { result } => {
                println!(
                    "\n✓ 解析完成！共处理 {} 个段落，耗时 {:?}",
                    result.stats.total_segments, result.stats.duration
                );
                break;
            }
        }
    }

    let result = parse_task.await??;

    // 输出结果
    println!("\n解析结果:");
    for segment in &result.segments {
        println!("- {}: {}", segment.name(), segment.format_type().as_str());
    }

    Ok(())
}
