use super::FormatParser;
use crate::error::Result;
use crate::schema::{ParsedSegment, SegmentDef};
use async_trait::async_trait;

pub struct ToonParser;

#[async_trait]
impl FormatParser for ToonParser {
    async fn parse(&self, content: Vec<u8>, definition: &SegmentDef) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;
        let trimmed = text.trim();

        // 如果是空内容，返回空对象
        if trimmed.is_empty() {
            let value = serde_json::json!({});
            return Ok(ParsedSegment::Toon {
                name: definition.name.clone(),
                value,
                raw: "".to_string(),
            });
        }

        // 使用 toon-format 库解码 TOON 格式
        match toon_format::decode::<serde_json::Value>(
            trimmed,
            &toon_format::DecodeOptions::default(),
        ) {
            Ok(value) => Ok(ParsedSegment::Toon {
                name: definition.name.clone(),
                value,
                raw: text,
            }),
            Err(e) => Err(crate::error::ParseError::InvalidFormat(format!(
                "Failed to parse TOON format: {}",
                e
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::FormatType;

    #[tokio::test]
    async fn test_parse_simple_toon() {
        let parser = ToonParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Toon,
            required: true,
        };

        let content = b"name: Alice\nage: 30".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toon { name, value, .. } => {
                assert_eq!(name, "data");
                assert_eq!(value["name"], "Alice");
                assert_eq!(value["age"], 30);
            }
            _ => panic!("Expected Toon segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toon_empty() {
        let parser = ToonParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Toon,
            required: true,
        };

        let content = b"".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toon { name, value, .. } => {
                assert_eq!(name, "data");
                assert!(value.is_object());
                assert!(value.as_object().unwrap().is_empty());
            }
            _ => panic!("Expected Toon segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toon_with_whitespace() {
        let parser = ToonParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Toon,
            required: true,
        };

        let content = b"  \n  name: Alice\nage: 30  \n  ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toon { value, .. } => {
                assert_eq!(value["name"], "Alice");
                assert_eq!(value["age"], 30);
            }
            _ => panic!("Expected Toon segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toon_array() {
        let parser = ToonParser;
        let def = SegmentDef {
            name: "users".to_string(),
            format: FormatType::Toon,
            required: true,
        };

        let content = b"users[2]{id,name}:\n  1,Alice\n  2,Bob".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toon { name, value, .. } => {
                assert_eq!(name, "users");
                assert!(value.is_object() || value.is_array());
            }
            _ => panic!("Expected Toon segment"),
        }
    }
}
