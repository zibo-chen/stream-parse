use crate::schema::FormatType;
use once_cell::sync::Lazy;
use regex::Regex;

static BLOCK_START_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^```(json|csv|toml|text|toon|yaml)?$").unwrap());

/// 块检测器
pub struct BlockDetector;

impl BlockDetector {
    /// 检测是否是代码块开始
    pub fn detect_block_start(line: &str) -> Option<FormatType> {
        let trimmed = line.trim();

        if !trimmed.starts_with("```") {
            return None;
        }

        // 检查是否是简单的代码块开始（3个反引号）
        if trimmed == "```" {
            return Some(FormatType::Text); // 默认文本格式
        }

        // 检查是否有格式标记
        if let Some(caps) = BLOCK_START_REGEX.captures(trimmed) {
            if let Some(format_str) = caps.get(1) {
                return FormatType::parse(format_str.as_str());
            } else {
                // 只有 ``` 没有格式标记
                return Some(FormatType::Text);
            }
        }

        None
    }

    /// 检测是否是代码块结束
    pub fn detect_block_end(line: &str) -> bool {
        line.trim() == "```"
    }

    /// 解析格式标记
    pub fn parse_format(marker: &str) -> Option<FormatType> {
        FormatType::parse(marker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_block_start_with_format() {
        assert_eq!(
            BlockDetector::detect_block_start("```json"),
            Some(FormatType::Json)
        );
        assert_eq!(
            BlockDetector::detect_block_start("```csv"),
            Some(FormatType::Csv)
        );
        assert_eq!(
            BlockDetector::detect_block_start("```toml"),
            Some(FormatType::Toml)
        );
        assert_eq!(
            BlockDetector::detect_block_start("```toon"),
            Some(FormatType::Toon)
        );
        assert_eq!(
            BlockDetector::detect_block_start("```yaml"),
            Some(FormatType::Yaml)
        );
    }

    #[test]
    fn test_detect_block_start_plain() {
        assert_eq!(
            BlockDetector::detect_block_start("```"),
            Some(FormatType::Text)
        );
    }

    #[test]
    fn test_detect_block_start_with_spaces() {
        assert_eq!(
            BlockDetector::detect_block_start("  ```json  "),
            Some(FormatType::Json)
        );
    }

    #[test]
    fn test_detect_block_start_invalid() {
        assert_eq!(BlockDetector::detect_block_start("not a block"), None);
        assert_eq!(BlockDetector::detect_block_start("```invalid"), None);
    }

    #[test]
    fn test_detect_block_end() {
        assert!(BlockDetector::detect_block_end("```"));
        assert!(BlockDetector::detect_block_end("  ```  "));
        assert!(!BlockDetector::detect_block_end("```json"));
        assert!(!BlockDetector::detect_block_end("some content"));
    }
}
