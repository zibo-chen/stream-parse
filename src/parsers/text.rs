use async_trait::async_trait;
use crate::error::Result;
use crate::schema::{SegmentDef, ParsedSegment};
use super::FormatParser;

pub struct TextParser;

#[async_trait]
impl FormatParser for TextParser {
    async fn parse(
        &self,
        content: Vec<u8>,
        definition: &SegmentDef,
    ) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;

        Ok(ParsedSegment::Text {
            name: definition.name.clone(),
            content: text,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::FormatType;

    #[tokio::test]
    async fn test_parse_text_basic() {
        let parser = TextParser;
        let def = SegmentDef {
            name: "notes".to_string(),
            format: FormatType::Text,
            required: false,
        };

        let content = b"This is plain text\nWith multiple lines".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Text { name, content } => {
                assert_eq!(name, "notes");
                assert_eq!(content, "This is plain text\nWith multiple lines");
            }
            _ => panic!("Expected Text segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_text_empty() {
        let parser = TextParser;
        let def = SegmentDef {
            name: "notes".to_string(),
            format: FormatType::Text,
            required: false,
        };

        let content = b"".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Text { content, .. } => {
                assert!(content.is_empty());
            }
            _ => panic!("Expected Text segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_text_unicode() {
        let parser = TextParser;
        let def = SegmentDef {
            name: "notes".to_string(),
            format: FormatType::Text,
            required: false,
        };

        let content = "你好世界\nHello World 🎉".as_bytes().to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Text { content, .. } => {
                assert!(content.contains("你好世界"));
                assert!(content.contains("🎉"));
            }
            _ => panic!("Expected Text segment"),
        }
    }
}
