use async_trait::async_trait;
use crate::error::Result;
use crate::schema::{SegmentDef, ParsedSegment};
use super::FormatParser;

pub struct CsvParser;

#[async_trait]
impl FormatParser for CsvParser {
    async fn parse(
        &self,
        content: Vec<u8>,
        definition: &SegmentDef,
    ) -> Result<ParsedSegment> {
        let text = String::from_utf8(content)?;

        if text.trim().is_empty() {
            return Ok(ParsedSegment::Csv {
                name: definition.name.clone(),
                headers: Vec::new(),
                rows: Vec::new(),
                raw: text,
            });
        }

        let mut reader = csv::Reader::from_reader(text.as_bytes());

        let headers = reader
            .headers()?
            .iter()
            .map(String::from)
            .collect::<Vec<_>>();

        let mut rows = Vec::new();

        for result in reader.records() {
            let record = result?;
            let row = record.iter().map(String::from).collect();
            rows.push(row);
        }

        Ok(ParsedSegment::Csv {
            name: definition.name.clone(),
            headers,
            rows,
            raw: text,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::FormatType;

    #[tokio::test]
    async fn test_parse_csv_basic() {
        let parser = CsvParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Csv,
            required: true,
        };

        let content = b"name,age\nAlice,30\nBob,25".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Csv {
                name,
                headers,
                rows,
                ..
            } => {
                assert_eq!(name, "data");
                assert_eq!(headers, vec!["name", "age"]);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0], vec!["Alice", "30"]);
                assert_eq!(rows[1], vec!["Bob", "25"]);
            }
            _ => panic!("Expected Csv segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_csv_empty() {
        let parser = CsvParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Csv,
            required: true,
        };

        let content = b"".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Csv {
                headers, rows, ..
            } => {
                assert!(headers.is_empty());
                assert!(rows.is_empty());
            }
            _ => panic!("Expected Csv segment"),
        }
    }

    #[tokio::test]
    async fn test_parse_csv_with_quotes() {
        let parser = CsvParser;
        let def = SegmentDef {
            name: "data".to_string(),
            format: FormatType::Csv,
            required: true,
        };

        let content = b"name,description\n\"Alice\",\"Hello, world\"".to_vec();
        let result = parser.parse(content, &def).await.unwrap();

        match result {
            ParsedSegment::Csv { rows, .. } => {
                assert_eq!(rows[0][1], "Hello, world");
            }
            _ => panic!("Expected Csv segment"),
        }
    }
}
