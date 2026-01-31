/// LLM 流式输出解析示例
///
/// 该示例模拟 LLM 流式输出的场景，可配置输出速度，
/// 在每个段落解析完成后立即打印，并支持强类型解析
///
/// 使用方法：
/// ```
/// # 快速演示（每秒1000字符，默认）
/// cargo run --example llm_streaming
///
/// # 模拟真实场景（每秒10字符）
/// cargo run --example llm_streaming -- 10
///
/// # 中等速度（每秒100字符）
/// cargo run --example llm_streaming -- 100
/// ```
use serde::Deserialize;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use stream_parse::{create_parser, ColumnDef, DataType, ParseEvent, ParseSchemaBuilder};
use tokio::io::{AsyncRead, ReadBuf};
use tokio::time::sleep;

// 定义强类型结构 - 库存分析
#[derive(Debug, Deserialize)]
struct InventoryAnalysis {
    total_products: u32,
    total_value: f64,
    total_stock_units: u32,
}

// 定义强类型结构 - 报告元数据
#[derive(Debug, Deserialize)]
struct ReportMetadata {
    report_type: String,
    department: String,
    #[allow(dead_code)]
    confidentiality: String,
}

// 定义强类型结构 - 报告
#[derive(Debug, Deserialize)]
struct Report {
    id: String,
    title: String,
    #[allow(dead_code)]
    generated_at: String,
    version: String,
    author: String,
    metadata: ReportMetadata,
}

// 定义强类型结构 - 团队成员
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct TeamMember {
    name: String,
    role: String,
    experience_years: u32,
    performance_rating: f64,
}

// 定义强类型结构 - 季度性能
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct QuarterlyPerformance {
    revenue_generated: u32,
    cost_savings: u32,
    product_launches: u32,
    customer_satisfaction: f64,
}

// 定义强类型结构 - 部门指标
#[derive(Debug, Deserialize)]
struct DepartmentMetrics {
    fiscal_year: u32,
    department_name: String,
    manager: String,
    team_size: u32,
}

// 模拟 LLM 的流式输出 - 带速度限制的 AsyncRead
struct ThrottledAsyncRead {
    data: Vec<u8>,
    position: usize,
    chars_per_second: usize,
    last_read_time: Option<tokio::time::Instant>,
}

impl ThrottledAsyncRead {
    fn new(data: Vec<u8>, chars_per_second: usize) -> Self {
        Self {
            data,
            position: 0,
            chars_per_second,
            last_read_time: None,
        }
    }
}

impl AsyncRead for ThrottledAsyncRead {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        // 检查是否到达文件末尾
        if self.position >= self.data.len() {
            return Poll::Ready(Ok(()));
        }

        // 第一次读取直接返回
        if self.last_read_time.is_none() {
            self.last_read_time = Some(tokio::time::Instant::now());
            let chunk_size = std::cmp::min(self.chars_per_second, self.data.len() - self.position);
            buf.put_slice(&self.data[self.position..self.position + chunk_size]);
            self.position += chunk_size;

            print!(".");
            let _ = io::stdout().flush();

            return Poll::Ready(Ok(()));
        }

        // 后续读取需要检查延迟
        let elapsed = self.last_read_time.unwrap().elapsed();
        let required_delay = Duration::from_secs(1);

        if elapsed >= required_delay {
            // 延迟已足够，读取下一批
            self.last_read_time = Some(tokio::time::Instant::now());
            let chunk_size = std::cmp::min(self.chars_per_second, self.data.len() - self.position);
            buf.put_slice(&self.data[self.position..self.position + chunk_size]);
            self.position += chunk_size;

            print!(".");
            let _ = io::stdout().flush();

            Poll::Ready(Ok(()))
        } else {
            // 延迟还不够，返回 Pending 并设置唤醒器
            let remaining_delay = required_delay - elapsed;
            let waker = cx.waker().clone();

            tokio::spawn(async move {
                sleep(remaining_delay).await;
                waker.wake();
            });

            Poll::Pending
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 从命令行参数获取速度，默认500字符/秒（快速演示）
    let chars_per_second: usize = env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);

    println!("=== LLM 流式输出解析示例 ===\n");
    println!(
        "模拟每秒输出 {} 个字符，每个段落解析完成后立即打印\n",
        chars_per_second
    );
    println!("包含的数据格式: CSV (products)、JSON (inventory_analysis)、TOML (report)、YAML (department_metrics)\n");

    // 定义解析模式
    let schema = ParseSchemaBuilder::new()
        .add_csv(
            "products",
            vec![
                ColumnDef::new("product_id", DataType::String),
                ColumnDef::new("product_name", DataType::String),
                ColumnDef::new("category", DataType::String),
                ColumnDef::new("price", DataType::Number),
                ColumnDef::new("stock", DataType::Number),
                ColumnDef::new("supplier", DataType::String),
                ColumnDef::new("last_updated", DataType::String),
            ],
            true,
        )
        .add_json("inventory_analysis", true)
        .add_toml("report", true)
        .add_yaml("department_metrics", true)
        .strict_mode(false) // 宽松模式，更好地处理流式输入
        .max_block_size(100 * 1024) // 100KB
        .build();

    // 创建解析器
    let (parser, mut events) = create_parser(schema).await;

    // 启动解析任务
    let parse_handle = tokio::spawn(async move {
        println!("开始模拟流式输出 (每秒{}个字符)...\n", chars_per_second);

        // 从文件读取所有内容
        let file_content = fs::read_to_string("res/case1.txt")?;
        let data = file_content.into_bytes();

        println!("接收数据进度: ");

        // 创建带速度限制的 AsyncRead
        let throttled_reader = ThrottledAsyncRead::new(data, chars_per_second);

        // 直接使用 throttled_reader 进行解析
        parser.parse(throttled_reader).await
    });

    // 实时处理解析事件
    println!("开始接收 LLM 输出...\n");

    let start_time = tokio::time::Instant::now();

    while let Some(event) = events.recv().await {
        match event {
            ParseEvent::SegmentParsed {
                segment,
                index,
                total,
            } => {
                let elapsed = start_time.elapsed();
                println!("\n");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!(
                    "✓ 段落 [{}/{}] 解析完成! [耗时: {:?}]",
                    index + 1,
                    total,
                    elapsed
                );
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

                // 根据不同类型段落进行强类型解析和打印
                match &segment {
                    stream_parse::ParsedSegment::Csv {
                        name,
                        headers,
                        rows,
                        raw: _,
                    } => {
                        println!("CSV 数据: {}", name);
                        println!("   列: {}", headers.join(", "));
                        println!("   行数: {}", rows.len());
                        println!("\n   前3行数据:");
                        for (i, row) in rows.iter().take(3).enumerate() {
                            println!("   {}. {}", i + 1, row.join(" | "));
                        }
                        if rows.len() > 3 {
                            println!("   ... 还有 {} 行", rows.len() - 3);
                        }
                    }

                    stream_parse::ParsedSegment::Json {
                        name,
                        value,
                        raw: _,
                    } => {
                        println!("JSON 数据: {}", name);

                        // 尝试强类型解析
                        if name == "inventory_analysis" {
                            if let Ok(analysis) = serde_json::from_value::<InventoryAnalysis>(
                                value["inventory_analysis"].clone(),
                            ) {
                                println!("\n   【强类型解析结果】");
                                println!("   总产品数: {}", analysis.total_products);
                                println!("   总价值: ${:.2}", analysis.total_value);
                                println!("   总库存: {} 件", analysis.total_stock_units);
                            }
                        }

                        // 显示原始 JSON（简化版）
                        println!("\n   内容摘要:");
                        if let Some(obj) = value.as_object() {
                            for (key, val) in obj.iter().take(5) {
                                let val_str = match val {
                                    serde_json::Value::Object(_) => "{...}".to_string(),
                                    serde_json::Value::Array(_) => "[...]".to_string(),
                                    _ => format!("{}", val),
                                };
                                println!("   - {}: {}", key, val_str);
                            }
                            if obj.len() > 5 {
                                println!("   ... 还有 {} 个字段", obj.len() - 5);
                            }
                        }
                    }

                    stream_parse::ParsedSegment::Toml {
                        name,
                        value,
                        raw: _,
                    } => {
                        println!("TOML 配置: {}", name);

                        // 尝试强类型解析
                        if name == "report" {
                            if let Ok(toml_str) = toml::to_string(value) {
                                if let Ok(report) = toml::from_str::<
                                    std::collections::HashMap<String, Report>,
                                >(&toml_str)
                                {
                                    if let Some(report_data) = report.get("report") {
                                        println!("\n   【强类型解析结果】");
                                        println!("   报告ID: {}", report_data.id);
                                        println!("   标题: {}", report_data.title);
                                        println!("   版本: {}", report_data.version);
                                        println!("   作者: {}", report_data.author);
                                        println!("   类型: {}", report_data.metadata.report_type);
                                        println!("   部门: {}", report_data.metadata.department);
                                    }
                                }
                            }
                        }

                        // 显示配置概要
                        println!("\n   配置项:");
                        if let Some(table) = value.as_table() {
                            for (key, _) in table.iter().take(5) {
                                println!("   - {}", key);
                            }
                            if table.len() > 5 {
                                println!("   ... 还有 {} 个配置项", table.len() - 5);
                            }
                        }
                    }

                    stream_parse::ParsedSegment::Text { name, content } => {
                        println!("文本: {}", name);
                        let lines: Vec<&str> = content.lines().collect();
                        println!("   行数: {}", lines.len());
                        println!("\n   内容:");
                        for line in lines.iter().take(5) {
                            if !line.trim().is_empty() {
                                println!("   {}", line);
                            }
                        }
                        if lines.len() > 5 {
                            println!("   ... 还有 {} 行", lines.len() - 5);
                        }
                    }

                    stream_parse::ParsedSegment::Toon {
                        name,
                        value,
                        raw: _,
                    } => {
                        println!("TOON 数据: {}", name);

                        // 显示内容摘要
                        println!("\n   内容摘要:");
                        if let Some(obj) = value.as_object() {
                            for (key, val) in obj.iter().take(5) {
                                let val_str = match val {
                                    serde_json::Value::Object(_) => "{...}".to_string(),
                                    serde_json::Value::Array(_) => "[...]".to_string(),
                                    _ => format!("{}", val),
                                };
                                println!("   - {}: {}", key, val_str);
                            }
                            if obj.len() > 5 {
                                println!("   ... 还有 {} 个字段", obj.len() - 5);
                            }
                        }
                    }

                    stream_parse::ParsedSegment::Yaml {
                        name,
                        value,
                        raw: _,
                    } => {
                        println!("YAML 数据: {}", name);

                        // 尝试强类型解析
                        if name == "department_metrics" {
                            if let Ok(metrics) = serde_json::from_value::<DepartmentMetrics>(
                                value["department_metrics"].clone(),
                            ) {
                                println!("\n   【强类型解析结果】");
                                println!("   财年: {}", metrics.fiscal_year);
                                println!("   部门: {}", metrics.department_name);
                                println!("   经理: {}", metrics.manager);
                                println!("   团队规模: {} 人", metrics.team_size);
                            }
                        }

                        // 显示内容摘要
                        println!("\n   内容摘要:");
                        if let Some(obj) = value.as_object() {
                            for (key, val) in obj.iter().take(5) {
                                let val_str = match val {
                                    serde_json::Value::Object(_) => "{...}".to_string(),
                                    serde_json::Value::Array(_) => "[...]".to_string(),
                                    _ => format!("{}", val),
                                };
                                println!("   - {}: {}", key, val_str);
                            }
                            if obj.len() > 5 {
                                println!("   ... 还有 {} 个字段", obj.len() - 5);
                            }
                        }
                    }
                }

                println!();
            }

            ParseEvent::ParseError {
                segment_name,
                error,
                raw_content: _,
            } => {
                eprintln!("✗ 解析错误 [{}]: {}", segment_name, error);
            }

            ParseEvent::Complete { result } => {
                println!("\n");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!("✓ 全部解析完成！");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!("\n统计信息:");
                println!("  - 总段落数: {}", result.stats.total_segments);
                println!("  - 总字节数: {}", result.stats.total_bytes);
                println!("  - 解析耗时: {:?}", result.stats.duration);
                println!("  - 跳过段落: {}", result.stats.skipped_segments);
                println!("\n总流式输出耗时: {:?}", start_time.elapsed());
                break;
            }
        }
    }

    // 等待解析完成
    let final_result = parse_handle.await??;

    println!("\n=== 完成 ===");
    println!("成功解析 {} 个段落", final_result.segments.len());

    Ok(())
}
