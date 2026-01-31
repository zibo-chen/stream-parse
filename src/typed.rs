use serde_json::Value as JsonValue;
use std::fmt;
use toml::Value as TomlValue;

/// 强类型转换错误
#[derive(Debug, Clone)]
pub enum TypeConversionError {
    TypeMismatch { expected: String, actual: String },
    MissingField(String),
    InvalidValue(String),
    DeserializationError(String),
}

impl fmt::Display for TypeConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeConversionError::TypeMismatch { expected, actual } => {
                write!(f, "Type mismatch: expected {}, got {}", expected, actual)
            }
            TypeConversionError::MissingField(field) => {
                write!(f, "Missing required field: {}", field)
            }
            TypeConversionError::InvalidValue(msg) => {
                write!(f, "Invalid value: {}", msg)
            }
            TypeConversionError::DeserializationError(msg) => {
                write!(f, "Deserialization error: {}", msg)
            }
        }
    }
}

impl std::error::Error for TypeConversionError {}

pub type TypeResult<T> = Result<T, TypeConversionError>;

/// 获取 JSON 值的类型名称
fn json_type_name(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "boolean",
        JsonValue::Number(_) => "number",
        JsonValue::String(_) => "string",
        JsonValue::Array(_) => "array",
        JsonValue::Object(_) => "object",
    }
    .to_string()
}

/// 强类型转换 trait
pub trait TypedDeserializer: Sized {
    /// 从 JSON Value 反序列化
    fn from_json(value: &JsonValue) -> TypeResult<Self>;

    /// 从 TOML Value 反序列化
    fn from_toml(value: &TomlValue) -> TypeResult<Self>;

    /// 从 TOON Value 反序列化 (解析后的 JSON Value)
    fn from_toon(value: &JsonValue) -> TypeResult<Self> {
        // 默认实现与 from_json 相同，因为 TOON 解析后就是 JSON
        Self::from_json(value)
    }
}

/// 实现标准类型的强类型转换
impl TypedDeserializer for String {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        value
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "string".to_string(),
                actual: json_type_name(value),
            })
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        value
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "string".to_string(),
                actual: format!("{:?}", value),
            })
    }
}

impl TypedDeserializer for i64 {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        value
            .as_i64()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "integer".to_string(),
                actual: json_type_name(value),
            })
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        value
            .as_integer()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "integer".to_string(),
                actual: format!("{:?}", value),
            })
    }
}

impl TypedDeserializer for f64 {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        value
            .as_f64()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "number".to_string(),
                actual: json_type_name(value),
            })
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        value
            .as_float()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "float".to_string(),
                actual: format!("{:?}", value),
            })
    }
}

impl TypedDeserializer for bool {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        value
            .as_bool()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "boolean".to_string(),
                actual: json_type_name(value),
            })
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        value
            .as_bool()
            .ok_or_else(|| TypeConversionError::TypeMismatch {
                expected: "boolean".to_string(),
                actual: format!("{:?}", value),
            })
    }
}

/// 强类型 JSON 对象包装器
pub struct TypedJsonValue<T: TypedDeserializer> {
    pub data: T,
}

impl<T: TypedDeserializer> TypedJsonValue<T> {
    /// 从 JSON Value 创建
    pub fn new(value: &JsonValue) -> TypeResult<Self> {
        let data = T::from_json(value)?;
        Ok(TypedJsonValue { data })
    }

    /// 从 JSON 字符串创建
    pub fn parse(json_str: &str) -> TypeResult<Self> {
        let value: JsonValue = serde_json::from_str(json_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        Self::new(&value)
    }

    /// 解包数据
    pub fn into_inner(self) -> T {
        self.data
    }
}

/// 强类型 TOML 对象包装器
pub struct TypedTomlValue<T: TypedDeserializer> {
    pub data: T,
}

impl<T: TypedDeserializer> TypedTomlValue<T> {
    /// 从 TOML Value 创建
    pub fn new(value: &TomlValue) -> TypeResult<Self> {
        let data = T::from_toml(value)?;
        Ok(TypedTomlValue { data })
    }

    /// 从 TOML 字符串创建
    pub fn parse(toml_str: &str) -> TypeResult<Self> {
        let value: TomlValue = toml::from_str(toml_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        Self::new(&value)
    }

    /// 解包数据
    pub fn into_inner(self) -> T {
        self.data
    }
}

/// 强类型 YAML 对象包装器
pub struct TypedYamlValue<T: TypedDeserializer> {
    pub data: T,
}

impl<T: TypedDeserializer> TypedYamlValue<T> {
    /// 从 YAML Value 创建
    pub fn new(value: &serde_yaml::Value) -> TypeResult<Self> {
        // 将 YAML Value 转换为 JSON Value
        let json_value: JsonValue = serde_json::to_value(value)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        let data = T::from_json(&json_value)?;
        Ok(TypedYamlValue { data })
    }

    /// 从 YAML 字符串创建
    pub fn parse(yaml_str: &str) -> TypeResult<Self> {
        let value: serde_yaml::Value = serde_yaml::from_str(yaml_str)
            .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
        Self::new(&value)
    }

    /// 解包数据
    pub fn into_inner(self) -> T {
        self.data
    }
}

/// 强类型字段提取器
pub struct TypedFieldExtractor<'a> {
    value: &'a JsonValue,
}

impl<'a> TypedFieldExtractor<'a> {
    pub fn new(value: &'a JsonValue) -> Self {
        TypedFieldExtractor { value }
    }

    /// 提取指定路径的字段，返回指定类型
    pub fn get_field<T: TypedDeserializer>(&self, path: &str) -> TypeResult<T> {
        let mut current = self.value;

        for key in path.split('.') {
            current = current
                .get(key)
                .ok_or_else(|| TypeConversionError::MissingField(path.to_string()))?;
        }

        T::from_json(current)
    }

    /// 提取指定路径的可选字段
    pub fn get_optional_field<T: TypedDeserializer>(&self, path: &str) -> TypeResult<Option<T>> {
        let mut current = self.value;

        for key in path.split('.') {
            match current.get(key) {
                Some(next) => current = next,
                None => return Ok(None),
            }
        }

        if current.is_null() {
            Ok(None)
        } else {
            T::from_json(current).map(Some)
        }
    }
}

/// TOML 强类型字段提取器
pub struct TypedTomlFieldExtractor<'a> {
    value: &'a TomlValue,
}

impl<'a> TypedTomlFieldExtractor<'a> {
    pub fn new(value: &'a TomlValue) -> Self {
        TypedTomlFieldExtractor { value }
    }

    /// 提取指定路径的字段，返回指定类型
    pub fn get_field<T: TypedDeserializer>(&self, path: &str) -> TypeResult<T> {
        let mut current = self.value;

        for key in path.split('.') {
            current = current
                .get(key)
                .ok_or_else(|| TypeConversionError::MissingField(path.to_string()))?;
        }

        T::from_toml(current)
    }

    /// 提取指定路径的可选字段
    pub fn get_optional_field<T: TypedDeserializer>(&self, path: &str) -> TypeResult<Option<T>> {
        let mut current = self.value;

        for key in path.split('.') {
            match current.get(key) {
                Some(next) => current = next,
                None => return Ok(None),
            }
        }

        if current.is_str() && current.as_str() == Some("") {
            Ok(None)
        } else {
            T::from_toml(current).map(Some)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_json_string() {
        let json = serde_json::json!("hello");
        let typed: TypedJsonValue<String> = TypedJsonValue::new(&json).unwrap();
        assert_eq!(typed.data, "hello");
    }

    #[test]
    fn test_typed_json_number() {
        let json = serde_json::json!(42);
        let typed: TypedJsonValue<i64> = TypedJsonValue::new(&json).unwrap();
        assert_eq!(typed.data, 42);
    }

    #[test]
    fn test_typed_json_bool() {
        let json = serde_json::json!(true);
        let typed: TypedJsonValue<bool> = TypedJsonValue::new(&json).unwrap();
        assert!(typed.data);
    }

    #[test]
    fn test_type_mismatch() {
        let json = serde_json::json!("not a number");
        let result: Result<TypedJsonValue<i64>, _> = TypedJsonValue::new(&json);
        assert!(result.is_err());
    }

    #[test]
    fn test_field_extractor() {
        let json = serde_json::json!({
            "user": {
                "name": "Alice",
                "age": 30
            }
        });

        let extractor = TypedFieldExtractor::new(&json);
        let name: String = extractor.get_field("user.name").unwrap();
        let age: i64 = extractor.get_field("user.age").unwrap();

        assert_eq!(name, "Alice");
        assert_eq!(age, 30);
    }

    #[test]
    fn test_missing_field() {
        let json = serde_json::json!({"name": "Alice"});
        let extractor = TypedFieldExtractor::new(&json);
        let result: Result<i64, _> = extractor.get_field("age");

        assert!(result.is_err());
    }

    #[test]
    fn test_optional_field() {
        let json = serde_json::json!({"name": "Alice", "email": null});
        let extractor = TypedFieldExtractor::new(&json);

        let name: Option<String> = extractor.get_optional_field("name").unwrap();
        let email: Option<String> = extractor.get_optional_field("email").unwrap();

        assert_eq!(name, Some("Alice".to_string()));
        assert_eq!(email, None);
    }

    #[test]
    fn test_toml_typed_value() {
        let toml_str = r#"
            name = "config"
            port = 8080
            enabled = true
        "#;

        let value: TomlValue = toml::from_str(toml_str).unwrap();
        let extractor = TypedTomlFieldExtractor::new(&value);

        let name: String = extractor.get_field("name").unwrap();
        let port: i64 = extractor.get_field("port").unwrap();
        let enabled: bool = extractor.get_field("enabled").unwrap();

        assert_eq!(name, "config");
        assert_eq!(port, 8080);
        assert!(enabled);
    }
}

// 为 JsonValue 和 TomlValue 实现 TypedDeserializer，以支持泛型值类型
impl TypedDeserializer for JsonValue {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        Ok(value.clone())
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        // 将 TOML Value 转换为 JSON Value
        toml_to_json_value(value)
    }

    fn from_toon(value: &JsonValue) -> TypeResult<Self> {
        Ok(value.clone())
    }
}

impl TypedDeserializer for TomlValue {
    fn from_json(value: &JsonValue) -> TypeResult<Self> {
        // 将 JSON Value 转换为 TOML Value
        json_to_toml_value(value)
    }

    fn from_toml(value: &TomlValue) -> TypeResult<Self> {
        Ok(value.clone())
    }

    fn from_toon(value: &JsonValue) -> TypeResult<Self> {
        // TOON 解析后是 JSON，需要转换为 TOML
        json_to_toml_value(value)
    }
}

// 辅助函数：将 TOML Value 转换为 JSON Value
fn toml_to_json_value(toml: &TomlValue) -> TypeResult<JsonValue> {
    let json_str = serde_json::to_string(toml)
        .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))?;
    serde_json::from_str(&json_str)
        .map_err(|e| TypeConversionError::DeserializationError(e.to_string()))
}

// 辅助函数：将 JSON Value 转换为 TOML Value
fn json_to_toml_value(json: &JsonValue) -> TypeResult<TomlValue> {
    match json {
        JsonValue::Null => Ok(TomlValue::String("null".to_string())), // TOML 没有 null
        JsonValue::Bool(b) => Ok(TomlValue::Boolean(*b)),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(TomlValue::Integer(i))
            } else if let Some(f) = n.as_f64() {
                Ok(TomlValue::Float(f))
            } else {
                Err(TypeConversionError::InvalidValue(
                    "Invalid number format".to_string(),
                ))
            }
        }
        JsonValue::String(s) => Ok(TomlValue::String(s.clone())),
        JsonValue::Array(arr) => {
            let toml_arr: Result<Vec<TomlValue>, _> = arr.iter().map(json_to_toml_value).collect();
            Ok(TomlValue::Array(toml_arr?))
        }
        JsonValue::Object(obj) => {
            let mut toml_table = toml::map::Map::new();
            for (key, value) in obj {
                toml_table.insert(key.clone(), json_to_toml_value(value)?);
            }
            Ok(TomlValue::Table(toml_table))
        }
    }
}
