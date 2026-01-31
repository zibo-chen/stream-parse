use crate::typed::{TypedDeserializer, TypeResult, TypeConversionError};
use serde_json::Value as JsonValue;

/// 强类型 JSON 解析结果
pub struct TypedJsonParseResult<T: TypedDeserializer> {
    pub data: T,
    pub raw: String,
}

impl<T: TypedDeserializer> TypedJsonParseResult<T> {
    /// 解析 JSON 字符串为强类型
    pub fn parse(json_str: &str) -> TypeResult<Self> {
        let trimmed = json_str.trim();
        
        if trimmed.is_empty() {
            return Err(TypeConversionError::InvalidValue(
                "Empty JSON string".to_string(),
            ));
        }

        let value: JsonValue = serde_json::from_str(trimmed)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        let data = T::from_json(&value)?;

        Ok(TypedJsonParseResult {
            data,
            raw: json_str.to_string(),
        })
    }

    /// 从 serde_json::Value 解析
    pub fn from_value(value: &JsonValue, raw: String) -> TypeResult<Self> {
        let data = T::from_json(value)?;
        Ok(TypedJsonParseResult { data, raw })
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

/// 使用泛型 deserialize 的强类型 JSON 解析器
pub struct StrictJsonParser;

impl StrictJsonParser {
    /// 使用 serde 反序列化到任意类型
    pub fn parse_strict<'a, T: serde::Deserialize<'a>>(json_str: &'a str) -> crate::error::Result<T> {
        let trimmed = json_str.trim();
        
        if trimmed.is_empty() {
            return Err(crate::error::ParseError::InvalidFormat(
                "Empty JSON string".to_string(),
            ));
        }

        serde_json::from_str(trimmed).map_err(|e| {
            crate::error::ParseError::Json(e)
        })
    }

    /// 验证 JSON 并转换为指定类型
    pub fn parse_and_validate<T: TypedDeserializer>(
        json_str: &str,
    ) -> TypeResult<T> {
        let value: JsonValue = serde_json::from_str(json_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        
        T::from_json(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_json_parse_string() {
        let json = r#""hello world""#;
        let result: TypeResult<String> = StrictJsonParser::parse_and_validate(json);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "hello world");
    }

    #[test]
    fn test_typed_json_parse_number() {
        let json = "42";
        let result: TypeResult<i64> = StrictJsonParser::parse_and_validate(json);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }

    #[test]
    fn test_typed_json_parse_bool() {
        let json = "true";
        let result: TypeResult<bool> = StrictJsonParser::parse_and_validate(json);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_typed_json_parse_invalid() {
        let json = r#"{"invalid json}"#;
        let result: TypeResult<String> = StrictJsonParser::parse_and_validate(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_json_parse_type_mismatch() {
        let json = r#""not a number""#;
        let result: TypeResult<i64> = StrictJsonParser::parse_and_validate(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_json_parse_result() {
        let json = "42";
        let result = TypedJsonParseResult::<i64>::parse(json);
        assert!(result.is_ok());
    }
}
