use crate::typed::{TypeConversionError, TypeResult, TypedDeserializer};
use serde_json::Value as JsonValue;

/// 强类型 TOON 解析结果
pub struct TypedToonParseResult<T: TypedDeserializer> {
    pub data: T,
    pub raw: String,
}

impl<T: TypedDeserializer> TypedToonParseResult<T> {
    /// 解析 TOON 字符串为强类型
    pub fn parse(toon_str: &str) -> TypeResult<Self> {
        let trimmed = toon_str.trim();

        if trimmed.is_empty() {
            return Err(TypeConversionError::InvalidValue(
                "Empty TOON string".to_string(),
            ));
        }

        // 使用 toon-format 库解码为 JsonValue (使用非严格模式)
        let opts = toon_format::DecodeOptions {
            strict: false,
            ..Default::default()
        };
        let value: JsonValue = toon_format::decode(trimmed, &opts)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        let data = T::from_toon(&value)?;

        Ok(TypedToonParseResult {
            data,
            raw: toon_str.to_string(),
        })
    }

    /// 从 JsonValue 解析 (TOON 解析后的结果)
    pub fn from_value(value: &JsonValue, raw: String) -> TypeResult<Self> {
        let data = T::from_toon(value)?;
        Ok(TypedToonParseResult { data, raw })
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

/// 使用泛型 deserialize 的强类型 TOON 解析器
pub struct StrictToonParser;

impl StrictToonParser {
    /// 使用 serde 反序列化到任意类型
    pub fn parse_strict<T: serde::de::DeserializeOwned>(toon_str: &str) -> crate::error::Result<T> {
        let trimmed = toon_str.trim();

        if trimmed.is_empty() {
            return Err(crate::error::ParseError::InvalidFormat(
                "Empty TOON string".to_string(),
            ));
        }

        // 先解码为 JsonValue，然后反序列化 (使用非严格模式)
        let opts = toon_format::DecodeOptions {
            strict: false,
            ..Default::default()
        };
        let value: JsonValue = toon_format::decode(trimmed, &opts).map_err(|e| {
            crate::error::ParseError::InvalidFormat(format!("TOON decode error: {}", e))
        })?;

        serde_json::from_value(value).map_err(crate::error::ParseError::Json)
    }

    /// 验证 TOON 并转换为指定类型
    pub fn parse_and_validate<T: TypedDeserializer>(toon_str: &str) -> TypeResult<T> {
        let opts = toon_format::DecodeOptions {
            strict: false,
            ..Default::default()
        };
        let value: JsonValue = toon_format::decode(toon_str, &opts)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;

        T::from_toon(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_toon_parse_string() {
        let toon = r#"message: "hello world""#;
        let mut opts = toon_format::DecodeOptions::default();
        opts.strict = false;
        let value: JsonValue = toon_format::decode(toon, &opts).unwrap();
        let result: TypeResult<String> = String::from_toon(value.get("message").unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "hello world");
    }

    #[test]
    fn test_typed_toon_parse_number() {
        let toon = r#"port: 8080"#;
        let mut opts = toon_format::DecodeOptions::default();
        opts.strict = false;
        let value: JsonValue = toon_format::decode(toon, &opts).unwrap();
        let result: TypeResult<i64> = i64::from_toon(value.get("port").unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 8080);
    }

    #[test]
    fn test_typed_toon_parse_bool() {
        let toon = r#"enabled: true"#;
        let mut opts = toon_format::DecodeOptions::default();
        opts.strict = false;
        let value: JsonValue = toon_format::decode(toon, &opts).unwrap();
        let result: TypeResult<bool> = bool::from_toon(value.get("enabled").unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn test_typed_toon_parse_result() {
        let toon = r#"
name: Alice
age: 30
active: true
"#;
        let result = TypedToonParseResult::<serde_json::Value>::parse(toon);
        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert_eq!(parsed.data["name"], "Alice");
        assert_eq!(parsed.data["age"], 30);
        assert_eq!(parsed.data["active"], true);
    }

    #[test]
    fn test_strict_toon_parser() {
        use serde::Deserialize;

        #[derive(Debug, Deserialize, PartialEq)]
        struct Config {
            name: String,
            age: u32,
            active: bool,
        }

        let toon = r#"
name: Alice
age: 30
active: true
"#;
        let result: crate::error::Result<Config> = StrictToonParser::parse_strict(toon);
        assert!(result.is_ok());

        let config = result.unwrap();
        assert_eq!(config.name, "Alice");
        assert_eq!(config.age, 30);
        assert_eq!(config.active, true);
    }

    #[test]
    fn test_typed_toon_empty() {
        let result = TypedToonParseResult::<String>::parse("");
        assert!(result.is_err());
    }

    #[test]
    fn test_typed_toon_invalid_format() {
        // 使用无效的 TOON 语法（未闭合的数组）
        let toon = r#"items[3{name,age}:"#;
        let result = TypedToonParseResult::<serde_json::Value>::parse(toon);
        assert!(result.is_err());
    }
}
