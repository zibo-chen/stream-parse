// 测试YAML格式与其他格式的集成
#[cfg(test)]
mod yaml_integration_tests {
    use stream_parse::{FormatType, StrictYamlParser, TypedYamlParseResult};

    #[test]
    fn test_yaml_format_detection() {
        // 测试 yaml 格式识别
        let format = FormatType::parse("yaml");
        assert!(format.is_some());
        assert_eq!(format.unwrap().as_str(), "yaml");

        // 测试 yml 格式识别
        let format_yml = FormatType::parse("yml");
        assert!(format_yml.is_some());
        assert_eq!(format_yml.unwrap().as_str(), "yaml");

        // 测试格式不识别
        let format_unknown = FormatType::parse("unknown");
        assert!(format_unknown.is_none());
    }

    #[test]
    fn test_simple_yaml_parsing() {
        let yaml_str = r#"
name: test
value: 123
active: true
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        assert_eq!(result.data["name"], "test");
        assert_eq!(result.data["value"], 123);
        assert_eq!(result.data["active"], true);
    }

    #[test]
    fn test_yaml_with_arrays() {
        let yaml_str = r#"
items:
  - name: item1
    id: 1
  - name: item2
    id: 2
  - name: item3
    id: 3
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        let items = result.data["items"].as_array().unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0]["name"], "item1");
        assert_eq!(items[1]["id"], 2);
        assert_eq!(items[2]["name"], "item3");
    }

    #[test]
    fn test_yaml_with_nested_structures() {
        let yaml_str = r#"
database:
  primary:
    host: localhost
    port: 5432
    credentials:
      username: admin
      password: secret
  replica:
    host: replica.example.com
    port: 5432
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        assert_eq!(result.data["database"]["primary"]["host"], "localhost");
        assert_eq!(
            result.data["database"]["primary"]["credentials"]["username"],
            "admin"
        );
        assert_eq!(
            result.data["database"]["replica"]["host"],
            "replica.example.com"
        );
    }

    #[test]
    fn test_yaml_strict_parser() {
        #[derive(serde::Deserialize)]
        struct Config {
            name: String,
            timeout: u32,
            enabled: bool,
        }

        let yaml_str = r#"
name: MyApp
timeout: 3000
enabled: true
"#;

        let config: Config = StrictYamlParser::parse_strict(yaml_str).unwrap();
        assert_eq!(config.name, "MyApp");
        assert_eq!(config.timeout, 3000);
        assert!(config.enabled);
    }

    #[test]
    fn test_yaml_vs_json_consistency() {
        let yaml_str = r#"
key1: value1
key2: 42
key3: true
"#;

        let json_str = r#"{"key1": "value1", "key2": 42, "key3": true}"#;

        let yaml_result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        let json_result: serde_json::Value = serde_json::from_str(json_str).unwrap();

        // YAML 和 JSON 应该产生相同的结构
        assert_eq!(yaml_result.data["key1"], json_result["key1"]);
        assert_eq!(yaml_result.data["key2"], json_result["key2"]);
        assert_eq!(yaml_result.data["key3"], json_result["key3"]);
    }

    #[test]
    fn test_yaml_type_conversion_errors() {
        let yaml_str = r#""not a number""#;

        let result: Result<i64, _> = StrictYamlParser::parse_and_validate(yaml_str);
        // 应该失败，因为字符串不能转换为 i64
        assert!(result.is_err());
    }

    #[test]
    fn test_yaml_empty_string_handling() {
        let yaml_str = "";

        let result: Result<TypedYamlParseResult<serde_json::Value>, _> =
            TypedYamlParseResult::parse(yaml_str);
        // 空字符串应该返回错误
        assert!(result.is_err());
    }

    #[test]
    fn test_yaml_raw_string_preservation() {
        let yaml_str = r#"
key1: value1
key2: value2
key3: value3
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        // 原始字符串应该被保留
        assert!(result.raw().contains("key1"));
        assert!(result.raw().contains("value1"));
    }

    #[test]
    fn test_yaml_unicode_support() {
        let yaml_str = r#"
name: 测试
description: This is a test 中文 mixed with English
emoji: "🎉 celebration"
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        assert_eq!(result.data["name"], "测试");
        assert!(result.data["description"]
            .as_str()
            .unwrap()
            .contains("中文"));
        assert!(result.data["emoji"].as_str().unwrap().contains("🎉"));
    }

    #[test]
    fn test_yaml_number_types() {
        let yaml_str = r#"
integer: 42
float: 3.14
negative: -10
scientific: 1e5
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        assert_eq!(result.data["integer"], 42);
        assert_eq!(result.data["float"], 3.14);
        assert_eq!(result.data["negative"], -10);
        // 科学计数法被解析为浮点数
        assert_eq!(result.data["scientific"].as_f64(), Some(100000.0));
    }

    #[test]
    fn test_yaml_boolean_variants() {
        let yaml_str = r#"
bool1: true
bool2: false
bool3: yes
bool4: no
bool5: on
bool6: off
"#;

        let result: TypedYamlParseResult<serde_json::Value> =
            TypedYamlParseResult::parse(yaml_str).unwrap();

        assert_eq!(result.data["bool1"], true);
        assert_eq!(result.data["bool2"], false);
        // 注意: serde_yaml 将 yes/no/on/off 解析为字符串，而不是布尔值
        // 这是 YAML 规范的变化。如果需要布尔值，应该使用 true/false
        assert_eq!(result.data["bool3"], "yes");
        assert_eq!(result.data["bool4"], "no");
        assert_eq!(result.data["bool5"], "on");
        assert_eq!(result.data["bool6"], "off");
    }
}
