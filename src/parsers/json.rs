use async_trait::async_trait;
use crate::error::Result;
use crate::schema::{SegmentDef, ParsedSegment};
use super::FormatParser;

pub struct JsonParser;

#[async_trait]
impl FormatParser for JsonParser {
    async fn parse(
        &self,
        content: Vec<u8>,
        definition: &SegmentDef,
    ) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;
        let trimmed = text.trim();

        // 如果是空内容，返回空对象
        if trimmed.is_empty() {
            let value = serde_json::json!({});
            return Ok(ParsedSegment::Json {
                name: definition.name.clone(),
                value,
                raw: "{}".to_string(),
            });
        }

        let value: serde_json::Value = serde_json::from_str(trimmed)?;

        Ok(ParsedSegment::Json {
            name: definition.name.clone(),
            value,
            raw: text,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::FormatType;

    #[tokio::test]
    async fn test_parse_valid_json() {
        let parser = JsonParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Json,
            required: true,
        };

        let content = br#"{"key": "value"}"#.to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Json { name, value, .. } => {
                assert_eq!(name, "test");
                assert_eq!(value["key"], "value");
            }
            _ => panic!("Expected Json segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_json_with_whitespace() {
        let parser = JsonParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Json,
            required: true,
        };

        let content = b"  \n  {\"key\": \"value\"}  \n  ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Json { value, .. } => {
                assert_eq!(value["key"], "value");
            }
            _ => panic!("Expected Json segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_empty_json() {
        let parser = JsonParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Json,
            required: true,
        };

        let content = b"   ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Json { value, .. } => {
                assert_eq!(value, serde_json::json!({}));
            }
            _ => panic!("Expected Json segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_invalid_json() {
        let parser = JsonParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Json,
            required: true,
        };

        let content = b"{invalid json}".to_vec();
        let result = parser.parse(content, &def).await;

        assert!(result.is_err());
    }
}
