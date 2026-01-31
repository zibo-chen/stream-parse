use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::mpsc;

use crate::detector::BlockDetector;
use crate::error::{ParseError, Result};
use crate::events::{ParseEvent, ParseResult, ParseStats};
use crate::parsers;
use crate::schema::{ParseSchema, ParsedSegment, SegmentDef};

/// 解析器状态
#[derive(Debug)]
enum ParserState {
    /// 等待下一个预期段落
    WaitingForSegment { expected_index: usize },

    /// 收集代码块内容
    CollectingBlock {
        segment_def: SegmentDef,
        content: Vec<u8>,
    },

    /// 全部完成
    Complete,
}

/// 流解析器
pub struct StreamParser {
    schema: ParseSchema,
    state: ParserState,
    collected_segments: Vec<ParsedSegment>,
    event_tx: mpsc::Sender<ParseEvent>,
}

impl StreamParser {
    /// 创建解析器
    pub fn new(schema: ParseSchema, event_tx: mpsc::Sender<ParseEvent>) -> Self {
        Self {
            schema,
            state: ParserState::WaitingForSegment { expected_index: 0 },
            collected_segments: Vec::new(),
            event_tx,
        }
    }

    /// 解析流
    pub async fn parse<R: AsyncRead + Unpin>(
        mut self,
        source: R,
    ) -> Result<ParseResult> {
        let start_time = Instant::now();
        let reader = BufReader::new(source);
        let mut lines = reader.lines();
        let mut total_bytes = 0;

        while let Some(line_result) = lines.next_line().await? {
            total_bytes += line_result.len() + 1; // +1 for newline

            let line = line_result;

            match &mut self.state {
                ParserState::WaitingForSegment { expected_index } => {
                    if let Some(format) = BlockDetector::detect_block_start(&line) {
                        let segment_def = self
                            .schema
                            .get_segment(*expected_index)
                            .ok_or({
                                ParseError::UnexpectedSegment(*expected_index)
                            })?
                            .clone();

                        // 验证格式匹配
                        if segment_def.format != format {
                            let error_msg = format!(
                                "Format mismatch: expected {}, got {}",
                                segment_def.format.as_str(),
                                format.as_str()
                            );

                            if self.schema.config.strict_mode {
                                return Err(ParseError::FormatMismatch {
                                    expected: segment_def.format.as_str().to_string(),
                                    actual: format.as_str().to_string(),
                                });
                            } else {
                                // 非严格模式下记录错误但继续
                                let _ = self
                                    .event_tx
                                    .send(ParseEvent::ParseError {
                                        segment_name: segment_def.name.clone(),
                                        error: error_msg,
                                        raw_content: String::new(),
                                    })
                                    .await;

                                continue;
                            }
                        }

                        self.state = ParserState::CollectingBlock {
                            segment_def,
                            content: Vec::new(),
                        };
                    }
                }

                ParserState::CollectingBlock {
                    segment_def,
                    content,
                } => {
                    if BlockDetector::detect_block_end(&line) {
                        // 解析内容
                        let parser = parsers::get_parser(&segment_def.format);
                        let segment = match parser
                            .parse(std::mem::take(content), segment_def)
                            .await
                        {
                            Ok(seg) => seg,
                            Err(err) => {
                                let raw_text = String::from_utf8_lossy(content);

                                let _ = self
                                    .event_tx
                                    .send(ParseEvent::ParseError {
                                        segment_name: segment_def.name.clone(),
                                        error: err.to_string(),
                                        raw_content: raw_text.to_string(),
                                    })
                                    .await;

                                if self.schema.config.strict_mode {
                                    return Err(err);
                                } else {
                                    // 非严格模式下跳过失败的段落
                                    self.state = ParserState::WaitingForSegment {
                                        expected_index: self.collected_segments.len(),
                                    };
                                    continue;
                                }
                            }
                        };

                        // 发送事件
                        let index = self.collected_segments.len();
                        let total = self.schema.segments.len();

                        let _ = self
                            .event_tx
                            .send(ParseEvent::SegmentParsed {
                                segment: segment.clone(),
                                index,
                                total,
                            })
                            .await;

                        self.collected_segments.push(segment);

                        // 检查是否完成或继续等待下一个段落
                        if self.collected_segments.len() >= self.schema.segments.len() {
                            self.state = ParserState::Complete;
                        } else {
                            self.state = ParserState::WaitingForSegment {
                                expected_index: self.collected_segments.len(),
                            };
                        }
                    } else {
                        // 添加行到内容，保留换行符以维持原始格式
                        content.extend_from_slice(line.as_bytes());
                        content.push(b'\n');

                        // 检查块大小限制
                        if content.len() > self.schema.config.max_block_size {
                            return Err(ParseError::BlockTooLarge {
                                size: content.len(),
                                max: self.schema.config.max_block_size,
                            });
                        }
                    }
                }

                ParserState::Complete => {
                    // 如果到了这里还有更多行，可能存在多余的内容
                    if !self.schema.config.allow_extra_text && !line.trim().is_empty() {
                        // 在严格模式下可选地报告这个问题
                        if self.schema.config.strict_mode {
                            eprintln!("Warning: extra content after all segments: {}", line);
                        }
                    }
                }
            }
        }

        // 验证完整性
        self.schema
            .validate_completeness(&self.collected_segments)?;

        let stats = ParseStats {
            total_segments: self.collected_segments.len(),
            total_bytes,
            duration: start_time.elapsed(),
            skipped_segments: 0,
        };

        let result = ParseResult {
            segments: self.collected_segments.clone(),
            stats,
        };

        // 发送完成事件
        let _ = self
            .event_tx
            .send(ParseEvent::Complete {
                result: result.clone(),
            })
            .await;

        Ok(result)
    }
}

/// 创建解析器和事件接收器
pub async fn create_parser(
    schema: ParseSchema,
) -> (StreamParser, mpsc::Receiver<ParseEvent>) {
    let (tx, rx) = mpsc::channel(32);
    let parser = StreamParser::new(schema, tx);
    (parser, rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::ParseSchemaBuilder;
    use std::io::Cursor;

    #[tokio::test]
    async fn test_basic_parsing() {
        let input = r#"```json
{"name": "test"}
```

```csv
id,name
1,Alice
2,Bob
```"#;

        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .add_csv("data", vec![], true)
            .build();

        let cursor = Cursor::new(input.as_bytes());
        let (parser, mut events) = create_parser(schema).await;

        let parse_task = tokio::spawn(async move { parser.parse(cursor).await });

        let mut segments = Vec::new();

        while let Some(event) = events.recv().await {
            match event {
                ParseEvent::SegmentParsed { segment, .. } => {
                    segments.push(segment);
                }
                ParseEvent::Complete { .. } => {
                    break;
                }
                _ => {}
            }
        }

        let result = parse_task.await.unwrap().unwrap();
        assert_eq!(result.segments.len(), 2);
    }

    #[tokio::test]
    async fn test_format_mismatch() {
        let input = r#"```csv
invalid
```"#;

        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .strict_mode(true)
            .build();

        let cursor = Cursor::new(input.as_bytes());
        let (parser, _events) = create_parser(schema).await;

        let result = parser.parse(cursor).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_missing_required_segment() {
        let input = r#"```json
{"name": "test"}
```"#;

        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .add_csv("data", vec![], true)
            .build();

        let cursor = Cursor::new(input.as_bytes());
        let (parser, _events) = create_parser(schema).await;

        let result = parser.parse(cursor).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_optional_segments() {
        let input = r#"```json
{"name": "test"}
```"#;

        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .add_csv("data", vec![], false) // 可选
            .build();

        let cursor = Cursor::new(input.as_bytes());
        let (parser, _events) = create_parser(schema).await;

        let result = parser.parse(cursor).await;

        assert!(result.is_ok());
    }
}
