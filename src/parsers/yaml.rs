use super::FormatParser;
use crate::error::Result;
use crate::schema::{ParsedSegment, SegmentDef};
use async_trait::async_trait;

pub struct YamlParser;

#[async_trait]
impl FormatParser for YamlParser {
    async fn parse(&self, content: Vec<u8>, definition: &SegmentDef) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;
        let trimmed = text.trim();

        // 如果是空内容，返回空对象
        if trimmed.is_empty() {
            let value = serde_json::json!({});
            return Ok(ParsedSegment::Yaml {
                name: definition.name.clone(),
                value,
                raw: "{}".to_string(),
            });
        }

        // 使用 serde_yaml 解析，然后转换为 JSON 值以保持一致性
        let yaml_value: serde_yaml::Value = serde_yaml::from_str(trimmed)?;
        let value: serde_json::Value = serde_json::to_value(yaml_value)?;

        Ok(ParsedSegment::Yaml {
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
    async fn test_parse_valid_yaml() {
        let parser = YamlParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Yaml,
            required: true,
        };

        let content = b"key: value".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Yaml { name, value, .. } => {
                assert_eq!(name, "test");
                assert_eq!(value["key"], "value");
            }
            _ => panic!("Expected Yaml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_yaml_with_list() {
        let parser = YamlParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Yaml,
            required: true,
        };

        let content = b"items:\n  - name: item1\n  - name: item2".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Yaml { value, .. } => {
                assert!(value["items"].is_array());
                assert_eq!(value["items"][0]["name"], "item1");
                assert_eq!(value["items"][1]["name"], "item2");
            }
            _ => panic!("Expected Yaml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_yaml_with_whitespace() {
        let parser = YamlParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Yaml,
            required: true,
        };

        let content = b"  \n  key: value  \n  ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Yaml { value, .. } => {
                assert_eq!(value["key"], "value");
            }
            _ => panic!("Expected Yaml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_empty_yaml() {
        let parser = YamlParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Yaml,
            required: true,
        };

        let content = b"   ".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Yaml { value, .. } => {
                assert_eq!(value, serde_json::json!({}));
            }
            _ => panic!("Expected Yaml segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_yaml_numbers() {
        let parser = YamlParser;
        let def = SegmentDef {
            name: "test".to_string(),
            format: FormatType::Yaml,
            required: true,
        };

        let content = b"port: 8080\nfloat_value: 3.14".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Yaml { value, .. } => {
                assert_eq!(value["port"], 8080);
                assert_eq!(value["float_value"], 3.14);
            }
            _ => panic!("Expected Yaml segment"),
        }
    }
}
