pub mod completion;
pub mod macros;
pub mod metadata;
pub mod parser;
pub mod schema;
pub mod validation;

pub use completion::{CompletionProvider, Suggestion, SuggestionType, SyntaxError};
pub use macros::{MetadataType, get_metadata_type};
pub use metadata::{MetadataField, MetadataRegistry};
pub use parser::{Expression, FilterParser, Operator, ParseError, Rule, Value};
pub use schema::{SchemaError, SchemaLoader, generate_sample_schema_json};
pub use validation::SemanticError;

/// 将过滤查询字符串解析为表达式树
///
/// # 参数
/// * `query` - 包含过滤查询的字符串
///
/// # 返回值
/// * `Result<Expression, ParseError>` - 解析后的表达式或错误
pub fn parse(query: &str) -> Result<Expression, ParseError> {
    FilterParser::parse_query(query)
}

/// 将表达式转换为JSON字符串
///
/// # 参数
/// * `expr` - 要转换的表达式
///
/// # 返回值
/// * `Result<String, serde_json::Error>` - JSON字符串或错误
pub fn to_json(expr: &Expression) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(expr)
}

/// 检查查询字符串的语法
///
/// # 参数
/// * `query` - 包含过滤查询的字符串
///
/// # 返回值
/// * `Vec<SyntaxError>` - 语法错误列表，如果没有错误则为空
pub fn validate_syntax(query: &str) -> Vec<SyntaxError> {
    completion::check_syntax(query)
}

/// 获取查询字符串在光标位置的代码补全建议
///
/// # 参数
/// * `query` - 包含过滤查询的字符串
/// * `cursor_position` - 查询中的光标位置
/// * `registry` - 元数据注册表
///
/// # 返回值
/// * `Vec<Suggestion>` - 补全建议列表
pub fn get_completions(
    query: &str,
    cursor_position: usize,
    registry: &MetadataRegistry,
) -> Vec<Suggestion> {
    let provider = CompletionProvider::new(registry);
    provider.get_suggestions(query, cursor_position)
}

/// 语义校验：字段是否存在
pub fn validate_semantics(expr: &Expression, registry: &MetadataRegistry) -> Vec<SemanticError> {
    validation::validate_fields(expr, registry)
}
