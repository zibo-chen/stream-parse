use crate::typed::{TypedDeserializer, TypeResult, TypeConversionError};
use toml::Value as TomlValue;

/// 强类型 TOML 解析结果
pub struct TypedTomlParseResult<T: TypedDeserializer> {
    pub data: T,
    pub raw: String,
}

impl<T: TypedDeserializer> TypedTomlParseResult<T> {
    /// 解析 TOML 字符串为强类型
    pub fn parse(toml_str: &str) -> TypeResult<Self> {
        let trimmed = toml_str.trim();
        
        if trimmed.is_empty() {
            return Err(TypeConversionError::InvalidValue(
                "Empty TOML string".to_string(),
            ));
        }

        let value: TomlValue = toml::from_str(trimmed)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        let data = T::from_toml(&value)?;

        Ok(TypedTomlParseResult {
            data,
            raw: toml_str.to_string(),
        })
    }

    /// 从 toml::Value 解析
    pub fn from_value(value: &TomlValue, raw: String) -> TypeResult<Self> {
        let data = T::from_toml(value)?;
        Ok(TypedTomlParseResult { data, raw })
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

/// 使用泛型 deserialize 的强类型 TOML 解析器
pub struct StrictTomlParser;

impl StrictTomlParser {
    /// 使用 serde 反序列化到任意类型
    pub fn parse_strict<T: serde::de::DeserializeOwned>(toml_str: &str) -> crate::error::Result<T> {
        let trimmed = toml_str.trim();
        
        if trimmed.is_empty() {
            return Err(crate::error::ParseError::InvalidFormat(
                "Empty TOML string".to_string(),
            ));
        }

        toml::from_str(trimmed).map_err(|e| {
            crate::error::ParseError::Toml(e)
        })
    }

    /// 验证 TOML 并转换为指定类型
    pub fn parse_and_validate<T: TypedDeserializer>(
        toml_str: &str,
    ) -> TypeResult<T> {
        let value: TomlValue = toml::from_str(toml_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        
        T::from_toml(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_toml_parse_string() {
        let toml = r#"key = "hello""#;
        let value: TomlValue = toml::from_str(toml).unwrap();
        let result: TypeResult<String> = String::from_toml(value.get("key").unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "hello");
    }

    #[test]
    fn test_typed_toml_parse_number() {
        let toml = r#"port = 8080"#;
        let value: TomlValue = toml::from_str(toml).unwrap();
        let result: TypeResult<i64> = i64::from_toml(value.get("port").unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 8080);
    }

    #[test]
    fn test_typed_toml_parse_bool() {
        let toml = r#"enabled = true"#;
        let value: TomlValue = toml::from_str(toml).unwrap();
        let result: TypeResult<bool> = bool::from_toml(value.get("enabled").unwrap());
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_typed_toml_parse_invalid() {
        let toml = r#"[invalid
        toml"#;
        let result: TypeResult<String> = StrictTomlParser::parse_and_validate(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_toml_parse_type_mismatch() {
        let toml = r#"value = "not a number""#;
        let value: TomlValue = toml::from_str(toml).unwrap();
        let result: TypeResult<i64> = i64::from_toml(value.get("value").unwrap());
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_toml_field_extractor() {
        let toml_str = r#"
            [database]
            host = "localhost"
            port = 5432
        "#;
        let value: TomlValue = toml::from_str(toml_str).unwrap();
        let extractor = crate::TypedTomlFieldExtractor::new(&value);
        
        let host: String = extractor.get_field("database.host").unwrap();
        let port: i64 = extractor.get_field("database.port").unwrap();
        
        assert_eq!(host, "localhost");
        assert_eq!(port, 5432);
    }
}
