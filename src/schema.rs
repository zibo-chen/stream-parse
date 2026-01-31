use crate::error::Result;
use serde::{Deserialize, Serialize};

/// 解析模式定义
#[derive(Debug, Clone)]
pub struct ParseSchema {
    pub segments: Vec<SegmentDef>,
    pub config: SchemaConfig,
}

/// 段落定义
#[derive(Debug, Clone)]
pub struct SegmentDef {
    pub name: String,
    pub format: FormatType,
    pub required: bool,
}

/// 格式类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatType {
    Json,
    Csv,
    Toml,
    Text,
    Toon,
    Yaml,
}

impl FormatType {
    pub fn as_str(&self) -> &'static str {
        match self {
            FormatType::Json => "json",
            FormatType::Csv => "csv",
            FormatType::Toml => "toml",
            FormatType::Text => "text",
            FormatType::Toon => "toon",
            FormatType::Yaml => "yaml",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "json" => Some(FormatType::Json),
            "csv" => Some(FormatType::Csv),
            "toml" => Some(FormatType::Toml),
            "text" => Some(FormatType::Text),
            "toon" => Some(FormatType::Toon),
            "yaml" | "yml" => Some(FormatType::Yaml),
            _ => None,
        }
    }
}

/// CSV 列定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnDef {
    pub name: String,
    pub data_type: DataType,
}

impl ColumnDef {
    pub fn new(name: impl Into<String>, data_type: DataType) -> Self {
        Self {
            name: name.into(),
            data_type,
        }
    }
}

/// 数据类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    String,
    Number,
    Boolean,
}

impl DataType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DataType::String => "string",
            DataType::Number => "number",
            DataType::Boolean => "boolean",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "string" => Some(DataType::String),
            "number" => Some(DataType::Number),
            "boolean" => Some(DataType::Boolean),
            _ => None,
        }
    }
}

/// 模式配置
#[derive(Debug, Clone)]
pub struct SchemaConfig {
    pub max_block_size: usize,
    pub strict_mode: bool,
    pub allow_extra_text: bool,
}

impl Default for SchemaConfig {
    fn default() -> Self {
        Self {
            max_block_size: 10 * 1024 * 1024, // 10 MB
            strict_mode: true,
            allow_extra_text: false,
        }
    }
}

/// 解析的段落
#[derive(Debug, Clone)]
pub enum ParsedSegment {
    Json {
        name: String,
        value: serde_json::Value,
        raw: String,
    },

    Csv {
        name: String,
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
        raw: String,
    },

    Toml {
        name: String,
        value: toml::Value,
        raw: String,
    },

    Text {
        name: String,
        content: String,
    },

    Toon {
        name: String,
        value: serde_json::Value,
        raw: String,
    },

    Yaml {
        name: String,
        value: serde_json::Value,
        raw: String,
    },
}

impl ParsedSegment {
    pub fn name(&self) -> &str {
        match self {
            ParsedSegment::Json { name, .. } => name,
            ParsedSegment::Csv { name, .. } => name,
            ParsedSegment::Toml { name, .. } => name,
            ParsedSegment::Text { name, .. } => name,
            ParsedSegment::Toon { name, .. } => name,
            ParsedSegment::Yaml { name, .. } => name,
        }
    }

    pub fn format_type(&self) -> FormatType {
        match self {
            ParsedSegment::Json { .. } => FormatType::Json,
            ParsedSegment::Csv { .. } => FormatType::Csv,
            ParsedSegment::Toml { .. } => FormatType::Toml,
            ParsedSegment::Text { .. } => FormatType::Text,
            ParsedSegment::Toon { .. } => FormatType::Toon,
            ParsedSegment::Yaml { .. } => FormatType::Yaml,
        }
    }
}

/// Schema 构建器
pub struct ParseSchemaBuilder {
    segments: Vec<SegmentDef>,
    config: SchemaConfig,
}

impl ParseSchemaBuilder {
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
            config: SchemaConfig::default(),
        }
    }

    /// 添加 JSON 段落
    pub fn add_json(mut self, name: impl Into<String>, required: bool) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Json,
            required,
        });
        self
    }

    /// 添加 CSV 段落
    pub fn add_csv(
        mut self,
        name: impl Into<String>,
        _columns: Vec<ColumnDef>,
        required: bool,
    ) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Csv,
            required,
        });
        self
    }

    /// 添加 TOML 段落
    pub fn add_toml(mut self, name: impl Into<String>, required: bool) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Toml,
            required,
        });
        self
    }

    /// 添加文本段落
    pub fn add_text(mut self, name: impl Into<String>, required: bool) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Text,
            required,
        });
        self
    }

    /// 添加 TOON 段落
    pub fn add_toon(mut self, name: impl Into<String>, required: bool) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Toon,
            required,
        });
        self
    }

    /// 添加 YAML 段落
    pub fn add_yaml(mut self, name: impl Into<String>, required: bool) -> Self {
        self.segments.push(SegmentDef {
            name: name.into(),
            format: FormatType::Yaml,
            required,
        });
        self
    }

    /// 设置严格模式
    pub fn strict_mode(mut self, strict: bool) -> Self {
        self.config.strict_mode = strict;
        self
    }

    /// 设置最大块大小
    pub fn max_block_size(mut self, size: usize) -> Self {
        self.config.max_block_size = size;
        self
    }

    /// 设置是否允许额外文本
    pub fn allow_extra_text(mut self, allow: bool) -> Self {
        self.config.allow_extra_text = allow;
        self
    }

    /// 构建 Schema
    pub fn build(self) -> ParseSchema {
        ParseSchema {
            segments: self.segments,
            config: self.config,
        }
    }
}

impl Default for ParseSchemaBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ParseSchema {
    pub fn builder() -> ParseSchemaBuilder {
        ParseSchemaBuilder::new()
    }

    /// 获取特定索引的段落定义
    pub fn get_segment(&self, index: usize) -> Option<&SegmentDef> {
        self.segments.get(index)
    }

    /// 验证所有必需段落是否都存在
    pub fn validate_completeness(&self, parsed_segments: &[ParsedSegment]) -> Result<()> {
        let parsed_names: std::collections::HashSet<_> =
            parsed_segments.iter().map(|s| s.name()).collect();

        for segment_def in &self.segments {
            if segment_def.required && !parsed_names.contains(segment_def.name.as_str()) {
                return Err(crate::error::ParseError::MissingSegment(
                    segment_def.name.clone(),
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_builder() {
        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .add_csv(
                "data",
                vec![
                    ColumnDef::new("id", DataType::Number),
                    ColumnDef::new("name", DataType::String),
                ],
                true,
            )
            .add_text("notes", false)
            .build();

        assert_eq!(schema.segments.len(), 3);
        assert_eq!(schema.segments[0].name, "config");
        assert_eq!(schema.segments[0].format, FormatType::Json);
        assert!(schema.segments[0].required);

        assert_eq!(schema.segments[1].name, "data");
        assert_eq!(schema.segments[1].format, FormatType::Csv);

        assert_eq!(schema.segments[2].name, "notes");
        assert!(!schema.segments[2].required);
    }

    #[test]
    fn test_format_type_roundtrip() {
        for format in &[FormatType::Json, FormatType::Csv, FormatType::Toml] {
            let s = format.as_str();
            let parsed = FormatType::parse(s).unwrap();
            assert_eq!(&parsed, format);
        }
    }

    #[test]
    fn test_validate_completeness() {
        let schema = ParseSchemaBuilder::new()
            .add_json("config", true)
            .add_json("result", false)
            .build();

        let segments = vec![ParsedSegment::Json {
            name: "config".to_string(),
            value: serde_json::json!({}),
            raw: "{}".to_string(),
        }];

        assert!(schema.validate_completeness(&segments).is_ok());
    }

    #[test]
    fn test_missing_required_segment() {
        let schema = ParseSchemaBuilder::new().add_json("config", true).build();

        let segments = vec![];

        assert!(schema.validate_completeness(&segments).is_err());
    }
}
