use async_trait::async_trait;
use crate::error::Result;
use crate::schema::{SegmentDef, ParsedSegment};
use super::FormatParser;

pub struct TomlParser;

#[async_trait]
impl FormatParser for TomlParser {
    async fn parse(
        &self,
        content: Vec<u8>,
        definition: &SegmentDef,
    ) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;
        let trimmed = text.trim();

        // 如果是空内容，返回空表
        if trimmed.is_empty() {
            let value = toml::Value::Table(toml::map::Map::new());
            return Ok(ParsedSegment::Toml {
                name: definition.name.clone(),
                value,
                raw: "".to_string(),
            });
        }

        let value: toml::Value = toml::from_str(trimmed)?;

        Ok(ParsedSegment::Toml {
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
    async fn test_parse_toml_basic() {
        let parser = TomlParser;
        let def = SegmentDef {
            name: "config".to_string(),
            format: FormatType::Toml,
            required: true,
        };

        let content = b"key = \"value\"\nnumber = 42".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toml { name, value, .. } => {
                assert_eq!(name, "config");
                assert_eq!(value["key"].as_str().unwrap(), "value");
                assert_eq!(value["number"].as_integer().unwrap(), 42);
            }
            _ => panic!("Expected Toml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toml_section() {
        let parser = TomlParser;
        let def = SegmentDef {
            name: "config".to_string(),
            format: FormatType::Toml,
            required: true,
        };

        let content = b"[database]\nurl = \"postgres://localhost\"".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toml { value, .. } => {
                assert_eq!(
                    value["database"]["url"].as_str().unwrap(),
                    "postgres://localhost"
                );
            }
            _ => panic!("Expected Toml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toml_empty() {
        let parser = TomlParser;
        let def = SegmentDef {
            name: "config".to_string(),
            format: FormatType::Toml,
            required: true,
        };

        let content = b"  ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Toml { value, .. } => {
                assert!(value.is_table());
            }
            _ => panic!("Expected Toml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_toml_invalid() {
        let parser = TomlParser;
        let def = SegmentDef {
            name: "config".to_string(),
            format: FormatType::Toml,
            required: true,
        };

        let content = b"invalid [ toml]".to_vec();
        let result = parser.parse(content, &def).await;

        assert!(result.is_err());
    }
}
