use crate::typed::{TypedDeserializer, TypeResult, TypeConversionError};
use serde_yaml::Value as YamlValue;

/// 强类型 YAML 解析结果
pub struct TypedYamlParseResult<T: TypedDeserializer> {
    pub data: T,
    pub raw: String,
}

impl<T: TypedDeserializer> TypedYamlParseResult<T> {
    /// 解析 YAML 字符串为强类型
    pub fn parse(yaml_str: &str) -> TypeResult<Self> {
        let trimmed = yaml_str.trim();
        
        if trimmed.is_empty() {
            return Err(TypeConversionError::InvalidValue(
                "Empty YAML string".to_string(),
            ));
        }

        let value: YamlValue = serde_yaml::from_str(trimmed)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        // 将 YAML Value 转换为 JSON Value 以使用现有的 TypedDeserializer 实现
        let json_value: serde_json::Value = serde_json::to_value(value)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        let data = T::from_json(&json_value)?;

        Ok(TypedYamlParseResult {
            data,
            raw: yaml_str.to_string(),
        })
    }

    /// 从 serde_yaml::Value 解析
    pub fn from_value(value: &YamlValue, raw: String) -> TypeResult<Self> {
        let json_value: serde_json::Value = serde_json::to_value(value)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        
        let data = T::from_json(&json_value)?;
        Ok(TypedYamlParseResult { data, raw })
    }

    /// 获取原始字符串
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// 解包数据
    pub fn into_data(self) -> T {
        self.data
    }
}

/// 使用泛型 deserialize 的强类型 YAML 解析器
pub struct StrictYamlParser;

impl StrictYamlParser {
    /// 使用 serde 反序列化到任意类型
    pub fn parse_strict<T: serde::de::DeserializeOwned>(yaml_str: &str) -> crate::error::Result<T> {
        let trimmed = yaml_str.trim();
        
        if trimmed.is_empty() {
            return Err(crate::error::ParseError::InvalidFormat(
                "Empty YAML string".to_string(),
            ));
        }

        serde_yaml::from_str(trimmed).map_err(|e| {
            crate::error::ParseError::InvalidFormat(e.to_string())
        })
    }

    /// 验证 YAML 并转换为指定类型
    pub fn parse_and_validate<T: TypedDeserializer>(
        yaml_str: &str,
    ) -> TypeResult<T> {
        let value: YamlValue = serde_yaml::from_str(yaml_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        
        // 将 YAML Value 转换为 JSON Value
        let json_value: serde_json::Value = serde_json::to_value(value)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        
        T::from_json(&json_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_yaml_parse_string() {
        let yaml = r#""hello world""#;
        let result: TypeResult<String> = StrictYamlParser::parse_and_validate(yaml);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "hello world");
    }

    #[test]
    fn test_typed_yaml_parse_number() {
        let yaml = "42";
        let result: TypeResult<i64> = StrictYamlParser::parse_and_validate(yaml);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }

    #[test]
    fn test_typed_yaml_parse_bool() {
        let yaml = "true";
        let result: TypeResult<bool> = StrictYamlParser::parse_and_validate(yaml);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_typed_yaml_parse_invalid() {
        let yaml = r#"{ invalid: yaml: }"#;
        let result: TypeResult<String> = StrictYamlParser::parse_and_validate(yaml);
        // 即使是有效的 YAML，如果不是字符串也会失败
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_yaml_parse_type_mismatch() {
        let yaml = r#""not a number""#;
        let result: TypeResult<i64> = StrictYamlParser::parse_and_validate(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_yaml_parse_result() {
        let yaml = "42";
        let result = TypedYamlParseResult::<i64>::parse(yaml);
        assert!(result.is_ok());
    }

    #[test]
    fn test_typed_yaml_parse_nested_structure() {
        let yaml = r#"
database:
  host: localhost
  port: 5432
"#;
        let result = TypedYamlParseResult::<serde_json::Value>::parse(yaml);
        assert!(result.is_ok());
        let parsed = result.unwrap();
        assert_eq!(parsed.data["database"]["host"], "localhost");
        assert_eq!(parsed.data["database"]["port"], 5432);
    }

    #[test]
    fn test_typed_yaml_parse_list() {
        let yaml = r#"
items:
  - name: item1
    value: 10
  - name: item2
    value: 20
"#;
        let result = TypedYamlParseResult::<serde_json::Value>::parse(yaml);
        assert!(result.is_ok());
        let parsed = result.unwrap();
        assert!(parsed.data["items"].is_array());
        assert_eq!(parsed.data["items"][0]["name"], "item1");
        assert_eq!(parsed.data["items"][1]["value"], 20);
    }
}
