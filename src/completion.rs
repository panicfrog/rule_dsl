use crate::metadata::MetadataRegistry;

/// 补全建议的类型
#[derive(Debug, Clone, PartialEq)]
pub enum SuggestionType {
    /// 字段名建议
    Field,
    /// 操作符建议
    Operator,
    /// 值建议
    Value,
    /// 逻辑操作符建议
    LogicalOperator,
}

/// 补全建议
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// 建议的文本
    pub text: String,
    /// 建议的类型
    pub suggestion_type: SuggestionType,
    /// 可选描述
    pub description: Option<String>,
}

/// 代码补全提供者
pub struct CompletionProvider<'a> {
    /// 对元数据注册表的引用
    registry: &'a MetadataRegistry,
}

impl<'a> CompletionProvider<'a> {
    /// 创建新的补全提供者
    pub fn new(registry: &'a MetadataRegistry) -> Self {
        Self { registry }
    }

    /// 获取查询中当前位置的补全建议
    pub fn get_suggestions(&self, query: &str, cursor_position: usize) -> Vec<Suggestion> {
        // 提取光标位置的标记
        let (token, context) = self.extract_current_token(query, cursor_position);

        match context {
            CompletionContext::Field => {
                // 建议字段名
                self.registry
                    .get_field_suggestions(&token)
                    .into_iter()
                    .map(|text| Suggestion {
                        text,
                        suggestion_type: SuggestionType::Field,
                        description: None,
                    })
                    .collect()
            }
            CompletionContext::Operator(field_name) => {
                // 根据字段类型建议操作符
                self.registry
                    .get_operator_suggestions(&field_name)
                    .into_iter()
                    .map(|text| Suggestion {
                        text,
                        suggestion_type: SuggestionType::Operator,
                        description: None,
                    })
                    .collect()
            }
            CompletionContext::LogicalOperator => {
                // 建议逻辑操作符
                vec![
                    Suggestion {
                        text: "AND".to_string(),
                        suggestion_type: SuggestionType::LogicalOperator,
                        description: Some("Logical AND".to_string()),
                    },
                    Suggestion {
                        text: "OR".to_string(),
                        suggestion_type: SuggestionType::LogicalOperator,
                        description: Some("Logical OR".to_string()),
                    },
                    Suggestion {
                        text: "NOT".to_string(),
                        suggestion_type: SuggestionType::LogicalOperator,
                        description: Some("Logical NOT".to_string()),
                    },
                ]
            }
            CompletionContext::Value => {
                // 目前没有值建议
                vec![]
            }
            CompletionContext::Unknown => {
                // 提供所有可能的建议
                let mut suggestions = Vec::new();

                // 字段建议
                suggestions.extend(self.registry.get_field_suggestions("").into_iter().map(
                    |text| Suggestion {
                        text,
                        suggestion_type: SuggestionType::Field,
                        description: None,
                    },
                ));

                // 逻辑操作符建议
                suggestions.push(Suggestion {
                    text: "AND".to_string(),
                    suggestion_type: SuggestionType::LogicalOperator,
                    description: Some("Logical AND".to_string()),
                });
                suggestions.push(Suggestion {
                    text: "OR".to_string(),
                    suggestion_type: SuggestionType::LogicalOperator,
                    description: Some("Logical OR".to_string()),
                });
                suggestions.push(Suggestion {
                    text: "NOT".to_string(),
                    suggestion_type: SuggestionType::LogicalOperator,
                    description: Some("Logical NOT".to_string()),
                });

                suggestions
            }
        }
    }

    /// 提取当前标记并确定补全上下文
    fn extract_current_token(
        &self,
        query: &str,
        cursor_position: usize,
    ) -> (String, CompletionContext) {
        // 简单实现用于演示
        // 真实实现会使用解析器来确定当前上下文

        // 提取当前标记
        let mut start = cursor_position;
        let mut end = cursor_position;

        // 查找标记开始位置
        while start > 0 && !is_token_separator(query.as_bytes()[start - 1]) {
            start -= 1;
        }

        // 查找标记结束位置
        while end < query.len() && !is_token_separator(query.as_bytes()[end]) {
            end += 1;
        }

        let current_token = if end > start {
            query[start..end].to_string()
        } else {
            String::new()
        };

        // 确定上下文
        self.determine_context(query, start, current_token)
    }

    /// 确定补全上下文
    fn determine_context(
        &self,
        query: &str,
        token_start: usize,
        current_token: String,
    ) -> (String, CompletionContext) {
        // 基于前驱标记的简单上下文确定
        // 真实实现会使用解析器来确定当前上下文

        // 向后查找上下文线索
        let before_token = &query[..token_start];
        let tokens: Vec<&str> = before_token.split_whitespace().collect();

        // 之前没有标记，必须是条件或逻辑操作符的开始
        if tokens.is_empty() {
            return (current_token, CompletionContext::Field);
        }

        let last_token = tokens.last().unwrap();

        // 在字段之后，我们期望一个操作符
        if self.registry.is_valid_field(last_token) {
            return (
                current_token,
                CompletionContext::Operator(last_token.to_string()),
            );
        }

        // 在 =, >, < 等操作符之后，我们期望一个值
        if [
            "=",
            "!=",
            ">",
            "<",
            ">=",
            "<=",
            "contains",
            "starts_with",
            "ends_with",
            "before",
            "after",
            "between",
            "in",
        ]
        .contains(last_token)
        {
            return (current_token, CompletionContext::Value);
        }

        // 在 AND, OR, ( 之后，我们期望一个字段或 NOT
        if ["AND", "OR", "and", "or", "("].contains(last_token) {
            return (current_token, CompletionContext::Field);
        }

        // 在完整条件之后，我们期望一个逻辑操作符
        if last_token == &")"
            || tokens.len() >= 3
                && ["\"", "true", "false"]
                    .iter()
                    .any(|&s| last_token.ends_with(s))
        {
            return (current_token, CompletionContext::LogicalOperator);
        }

        (current_token, CompletionContext::Unknown)
    }
}

/// 代码补全的上下文
#[derive(Debug, Clone, PartialEq)]
pub enum CompletionContext {
    /// 期望字段名
    Field,
    /// 期望操作符
    Operator(String), // 字段名
    /// 期望值
    Value,
    /// 期望逻辑操作符
    LogicalOperator,
    /// 未知上下文
    Unknown,
}

/// 检查字符是否为标记分隔符
fn is_token_separator(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'(' | b')' | b'"')
}

/// 语法检查错误
#[derive(Debug, Clone)]
pub struct SyntaxError {
    /// 行号 (从1开始)
    pub line: usize,
    /// 列号 (从1开始)
    pub column: usize,
    /// 错误信息
    pub message: String,
}

/// 检查查询语法并返回任何错误
pub fn check_syntax(query: &str) -> Vec<SyntaxError> {
    use crate::parser::ParseError;

    // 预检：捕获连续的二元逻辑操作符（如 AND OR、OR AND、&& || 等），
    // 以更贴合人类直觉的方式在第二个操作符处报错
    if let Some(err) = detect_consecutive_binary_logical_operators(query) {
        return vec![err];
    }

    match crate::parser::FilterParser::parse_query(query) {
        Ok(_) => vec![], // 没有语法错误
        Err(e) => {
            match e {
                ParseError::PestError(pest_err) => {
                    // 从 pest 错误中提取位置信息
                    let (line, column): (usize, usize) = match pest_err.location {
                        pest::error::InputLocation::Pos(pos) => {
                            // 计算行号和列号
                            let mut line_num = 1;
                            let mut col_num = 1;

                            for (i, ch) in query.chars().enumerate() {
                                if i >= pos {
                                    break;
                                }
                                if ch == '\n' {
                                    line_num += 1;
                                    col_num = 1;
                                } else {
                                    col_num += 1;
                                }
                            }

                            (line_num, col_num)
                        }
                        pest::error::InputLocation::Span((start, _end)) => {
                            // 使用起始位置计算行号和列号
                            let mut line_num = 1;
                            let mut col_num = 1;

                            for (i, ch) in query.chars().enumerate() {
                                if i >= start {
                                    break;
                                }
                                if ch == '\n' {
                                    line_num += 1;
                                    col_num = 1;
                                } else {
                                    col_num += 1;
                                }
                            }

                            (line_num, col_num)
                        }
                    };

                    // 构建更友好的错误消息，保留原来的格式
                    let friendly_message = match &pest_err.variant {
                        pest::error::ErrorVariant::ParsingError { positives, .. } => {
                            let base_message = if positives.is_empty() {
                                "unexpected input".to_string()
                            } else {
                                let expected: Vec<String> = positives
                                    .iter()
                                    .map(|rule| get_friendly_rule_name(rule))
                                    .collect();
                                format!("expected {}", expected.join(", "))
                            };

                            // 创建原来的错误格式，包含行指示器
                            format!(
                                "Parse error:  --> {}:{}\n  |\n{} | {}\n  |{}^---\n  |\n  = {}",
                                line,
                                column,
                                line,
                                query,
                                " ".repeat(column.saturating_sub(1) + 4), // 4 为 " | " 的长度加1
                                base_message
                            )
                        }
                        pest::error::ErrorVariant::CustomError { message } => {
                            format!(
                                "Parse error:  --> {}:{}\n  |\n{} | {}\n  |{}^---\n  |\n  = {}",
                                line,
                                column,
                                line,
                                query,
                                " ".repeat(column.saturating_sub(1) + 4),
                                message
                            )
                        }
                    };

                    vec![SyntaxError {
                        line,
                        column,
                        message: friendly_message,
                    }]
                }
                other_error => {
                    // 对于其他类型的错误，使用默认处理
                    vec![SyntaxError {
                        line: 1,
                        column: 1,
                        message: format!("Parse error: {}", other_error),
                    }]
                }
            }
        }
    }
}

/// 判断是否为二元逻辑操作符（不包含一元 NOT）
fn is_binary_logical_op(tok: &str) -> bool {
    matches!(tok, "AND" | "and" | "OR" | "or" | "&&" | "||")
}

/// 在原始字符串中对连续二元逻辑操作符进行检测，并返回带位置的错误
fn detect_consecutive_binary_logical_operators(query: &str) -> Option<SyntaxError> {
    // 基于空白切分以获取 token，同时需要追踪每个 token 的起始位置
    let mut tokens_with_pos: Vec<(String, usize)> = Vec::new();
    let mut cursor = 0usize;
    for raw in query.split_whitespace() {
        if raw.is_empty() {
            continue;
        }
        if let Some(rel) = query[cursor..].find(raw) {
            let start = cursor + rel;
            tokens_with_pos.push((raw.to_string(), start));
            cursor = start + raw.len();
        }
    }

    let mut last_was_binary = false;
    for (tok, start) in tokens_with_pos.into_iter() {
        let is_binary = is_binary_logical_op(&tok);
        if last_was_binary && is_binary {
            // 在第二个操作符的开头报错，使用可视化标记块
            let (line, column) = byte_index_to_line_col(query, start);
            let msg = render_error_block(
                query,
                start,
                &format!(
                    "expected a condition after previous operator, found '{}'",
                    tok
                ),
            );
            return Some(SyntaxError {
                line,
                column,
                message: msg,
            });
        }
        last_was_binary = is_binary && tok.to_uppercase() != "NOT";
    }
    None
}

/// 将字节起始索引转换为 (行, 列)
fn byte_index_to_line_col(s: &str, byte_index: usize) -> (usize, usize) {
    let mut line_num = 1usize;
    let mut col_num = 1usize;
    for (i, ch) in s.chars().enumerate() {
        if i >= byte_index {
            break;
        }
        if ch == '\n' {
            line_num += 1;
            col_num = 1;
        } else {
            col_num += 1;
        }
    }
    (line_num, col_num)
}

/// 渲染带箭头的错误块，模仿 pest 的输出样式
fn render_error_block(query: &str, byte_index: usize, base_message: &str) -> String {
    let (line, column) = byte_index_to_line_col(query, byte_index);
    // 取出该行内容
    let (line_start, line_end) = line_byte_bounds(query, line);
    let line_text = &query[line_start..line_end];
    let marker_prefix = format!("{} | ", line);
    let spaces = " ".repeat(marker_prefix.len() + column.saturating_sub(1));
    format!(
        "Parse error:  --> {}:{}\n  |\n{}{}\n  |{}^---\n  |\n  = {}",
        line, column, marker_prefix, line_text, spaces, base_message
    )
}

/// 获取给定行号的字节起止索引（行号从 1 开始）
fn line_byte_bounds(s: &str, target_line: usize) -> (usize, usize) {
    let mut current_line = 1usize;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        if current_line == target_line {
            // 已到目标行，继续找行尾
            if ch == '\n' {
                return (start, i);
            }
        } else if ch == '\n' {
            current_line += 1;
            start = i + 1; // 下一行的起始（跳过换行）
        }
    }
    // 文件末尾或单行情况
    (start, s.len())
}

/// 将 pest 规则转换为友好的名称
fn get_friendly_rule_name(rule: &crate::parser::Rule) -> String {
    use crate::parser::Rule;

    match rule {
        Rule::identifier => "field name".to_string(),
        Rule::string_literal => "string literal".to_string(),
        Rule::number => "number".to_string(),
        Rule::boolean => "boolean".to_string(),
        Rule::date => "date".to_string(),
        Rule::datetime => "datetime".to_string(),
        Rule::enum_value => "enum value".to_string(),
        Rule::AND => "AND".to_string(),
        Rule::OR => "OR".to_string(),
        Rule::NOT => "NOT".to_string(),
        Rule::EQUALS => "equals (=)".to_string(),
        Rule::NOT_EQUALS => "not equals (!=)".to_string(),
        Rule::GREATER_THAN => "greater than (>)".to_string(),
        Rule::LESS_THAN => "less than (<)".to_string(),
        Rule::GREATER_EQUALS => "greater or equal (>=)".to_string(),
        Rule::LESS_EQUALS => "less or equal (<=)".to_string(),
        Rule::CONTAINS => "CONTAINS".to_string(),
        Rule::STARTS_WITH => "STARTS_WITH".to_string(),
        Rule::ENDS_WITH => "ENDS_WITH".to_string(),
        Rule::BEFORE => "BEFORE".to_string(),
        Rule::AFTER => "AFTER".to_string(),
        Rule::BETWEEN => "BETWEEN".to_string(),
        Rule::IN => "IN".to_string(),
        Rule::condition => "condition".to_string(),
        Rule::expression => "expression".to_string(),
        Rule::term => "term".to_string(),
        Rule::factor => "factor".to_string(),
        Rule::open_paren => "left parenthesis ((".to_string(),
        Rule::close_paren => "right parenthesis ))".to_string(),
        Rule::value_list => "value list".to_string(),
        _ => format!("{:?}", rule),
    }
}
