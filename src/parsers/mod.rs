pub mod csv;
pub mod json;
pub mod text;
pub mod toml;
pub mod toon;
pub mod yaml;

use crate::error::Result;
use crate::schema::{FormatType, ParsedSegment, SegmentDef};
use async_trait::async_trait;

/// 格式解析器统一接口
#[async_trait]
pub trait FormatParser: Send + Sync {
    async fn parse(&self, content: Vec<u8>, definition: &SegmentDef) -> Result<ParsedSegment>;
}

/// 获取对应格式的解析器
pub fn get_parser(format: &FormatType) -> Box<dyn FormatParser> {
    match format {
        FormatType::Json => Box::new(json::JsonParser),
        FormatType::Csv => Box::new(csv::CsvParser),
        FormatType::Toml => Box::new(toml::TomlParser),
        FormatType::Text => Box::new(text::TextParser),
        FormatType::Toon => Box::new(toon::ToonParser),
        FormatType::Yaml => Box::new(yaml::YamlParser),
    }
}
