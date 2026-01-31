use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum ParseEvent {
    /// 段落解析完成
    SegmentParsed {
        segment: crate::schema::ParsedSegment,
        index: usize,
        total: usize,
    },

    /// 解析错误
    ParseError {
        segment_name: String,
        error: String,
        raw_content: String,
    },

    /// 流结束
    Complete { result: ParseResult },
}

/// 解析结果统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseStats {
    pub total_segments: usize,
    pub total_bytes: usize,
    pub duration: Duration,
    pub skipped_segments: usize,
}

/// 完整的解析结果
#[derive(Debug, Clone)]
pub struct ParseResult {
    pub segments: Vec<crate::schema::ParsedSegment>,
    pub stats: ParseStats,
}
