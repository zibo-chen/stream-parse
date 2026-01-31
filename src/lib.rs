// 主模块导出
pub mod detector;
pub mod error;
pub mod events;
pub mod parser;
pub mod parsers;
pub mod schema;
pub mod typed;
pub mod typed_json;
pub mod typed_toml;
pub mod typed_toon;
pub mod typed_yaml;

// 公开导出主要类型
pub use error::{ParseError, Result};
pub use events::{ParseEvent, ParseResult, ParseStats};
pub use parser::{create_parser, StreamParser};
pub use schema::{
    ColumnDef, DataType, FormatType, ParseSchema, ParseSchemaBuilder, ParsedSegment, SchemaConfig,
    SegmentDef,
};
pub use typed::{
    TypeConversionError, TypeResult, TypedDeserializer, TypedFieldExtractor, TypedJsonValue,
    TypedTomlFieldExtractor, TypedTomlValue, TypedYamlValue,
};
pub use typed_json::{StrictJsonParser, TypedJsonParseResult};
pub use typed_toml::{StrictTomlParser, TypedTomlParseResult};
pub use typed_toon::{StrictToonParser, TypedToonParseResult};
pub use typed_yaml::{StrictYamlParser, TypedYamlParseResult};

/// 库版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}
