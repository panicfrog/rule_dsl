use pest::Parser;
use pest::iterators::Pair;
use pest_derive::Parser;
use thiserror::Error;
use serde::Serialize;

// 让 pest_derive 生成 Rule 枚举
#[derive(Parser)]
#[grammar = "parser/grammar.pest"]
pub struct FilterParser;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Parse error: {0}")]
    PestError(#[from] pest::error::Error<Rule>),
    
    #[error("Invalid syntax: {0}")]
    SyntaxError(String),
    
    #[error("Invalid value: {0}")]
    ValueError(String),
    
    #[error("Unexpected token: {0}")]
    UnexpectedToken(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Operator {
    // 字符串操作符
    Contains,
    StartsWith,
    EndsWith,
    
    // 数值操作符
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    GreaterEquals,
    LessEquals,
    
    // 日期操作符
    Before,
    After,
    Between,
    
    // 集合操作符
    In,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Value {
    String(String),
    Number(f64),
    Boolean(bool),
    Date(String),
    DateTime(String),
    /// 枚举变体，表示枚举值
    EnumValue(String),
    List(Vec<Value>),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Expression {
    Condition {
        field: String,
        operator: Operator,
        value: Value,
    },
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
    Not(Box<Expression>),
}

impl FilterParser {
    pub fn parse_query(input: &str) -> Result<Expression, ParseError> {
        let pairs = FilterParser::parse(Rule::filter_query, input)?;
        
        // 获取第一个（也是唯一一个）匹配项，即表达式
        let pair = pairs.peek().ok_or_else(|| ParseError::SyntaxError("Empty input".to_string()))?;
        
        // 解析表达式
        Self::parse_expression(pair)
    }
    
    fn parse_expression(pair: Pair<Rule>) -> Result<Expression, ParseError> {
        match pair.as_rule() {
            Rule::expression => {
                let mut pairs = pair.into_inner();
                
                // 获取第一个项
                let first_term = pairs.next()
                    .ok_or_else(|| ParseError::SyntaxError("Expected a term".to_string()))?;
                let mut expr = Self::parse_term(first_term)?;
                
                // 使用迭代器处理 OR 项
                let mut iter = pairs.into_iter().peekable();
                while iter.peek().is_some() {
                    // 跳过 OR 操作符
                    iter.next();
                    
                    if let Some(term_pair) = iter.next() {
                        let right = Self::parse_term(term_pair)?;
                        expr = Expression::Or(Box::new(expr), Box::new(right));
                    }
                }
                
                Ok(expr)
            },
            Rule::term => Self::parse_term(pair),
            Rule::factor => Self::parse_factor(pair),
            Rule::condition => Self::parse_condition(pair),
            _ => Err(ParseError::UnexpectedToken(format!("Unexpected token: {:?}", pair.as_rule()))),
        }
    }
    
    fn parse_term(pair: Pair<Rule>) -> Result<Expression, ParseError> {
        let mut pairs = pair.into_inner();
        
        // 获取第一个因子
        let first_factor = pairs.next()
            .ok_or_else(|| ParseError::SyntaxError("Expected a factor".to_string()))?;
        let mut expr = Self::parse_factor(first_factor)?;
        
        // 使用迭代器处理 AND 因子
        let mut iter = pairs.into_iter().peekable();
        while iter.peek().is_some() {
            // 跳过 AND 操作符
            iter.next();
            
            if let Some(factor_pair) = iter.next() {
                let right = Self::parse_factor(factor_pair)?;
                expr = Expression::And(Box::new(expr), Box::new(right));
            }
        }
        
        Ok(expr)
    }
    
    fn parse_factor(pair: Pair<Rule>) -> Result<Expression, ParseError> {
        let mut pairs = pair.into_inner();
        
        // 检查 NOT 操作符
        let first = pairs.next()
            .ok_or_else(|| ParseError::SyntaxError("Expected a condition or expression".to_string()))?;
        
        if first.as_rule() == Rule::NOT {
            let expr_pair = pairs.next()
                .ok_or_else(|| ParseError::SyntaxError("Expected an expression after NOT".to_string()))?;
            
            let expr = match expr_pair.as_rule() {
                Rule::condition => Self::parse_condition(expr_pair)?,
                Rule::expression => Self::parse_expression(expr_pair)?,
                _ => return Err(ParseError::UnexpectedToken(format!("Unexpected token after NOT: {:?}", expr_pair.as_rule()))),
            };
            
            return Ok(Expression::Not(Box::new(expr)));
        }
        
        // 检查括号表达式
        if first.as_rule() == Rule::open_paren {
            // 我们期望: open_paren ~ expression ~ close_paren
            let expr_pair = pairs.next()
                .ok_or_else(|| ParseError::SyntaxError("Expected an expression after open parenthesis".to_string()))?;
            
            // 跳过 close_paren (如果需要可以验证它)
            pairs.next(); // close_paren
            
            return Self::parse_expression(expr_pair);
        }
        
        // 不是 NOT 操作符或括号表达式，解析为条件
        match first.as_rule() {
            Rule::condition => Self::parse_condition(first),
            _ => Err(ParseError::UnexpectedToken(format!("Unexpected token: {:?}", first.as_rule()))),
        }
    }
    
    fn parse_condition(pair: Pair<Rule>) -> Result<Expression, ParseError> {
        let mut pairs = pair.into_inner();
        
        // 获取字段名
        let field = pairs.next()
            .ok_or_else(|| ParseError::SyntaxError("Expected a field name".to_string()))?;
        let field_name = field.as_str().to_string();
        
        // 获取操作符
        let operator_pair = pairs.next()
            .ok_or_else(|| ParseError::SyntaxError("Expected an operator".to_string()))?;
        let operator = Self::parse_operator(operator_pair)?;
        
        // 获取值
        let value_pair = pairs.next()
            .ok_or_else(|| ParseError::SyntaxError("Expected a value".to_string()))?;
        let value = Self::parse_value(value_pair)?;
        
        // 对于 BETWEEN 操作符，我们需要另一个值
        if let Operator::Between = operator {
            // 跳过 AND 操作符
            pairs.next();
            
            let second_value_pair = pairs.next()
                .ok_or_else(|| ParseError::SyntaxError("Expected a second value for BETWEEN".to_string()))?;
            let second_value = Self::parse_value(second_value_pair)?;
            
            // 创建值列表
            let values = vec![value, second_value];
            
            return Ok(Expression::Condition {
                field: field_name,
                operator,
                value: Value::List(values),
            });
        }
        
        Ok(Expression::Condition {
            field: field_name,
            operator,
            value,
        })
    }
    
    fn parse_operator(pair: Pair<Rule>) -> Result<Operator, ParseError> {
        match pair.as_rule() {
            Rule::CONTAINS => Ok(Operator::Contains),
            Rule::STARTS_WITH => Ok(Operator::StartsWith),
            Rule::ENDS_WITH => Ok(Operator::EndsWith),
            Rule::EQUALS => Ok(Operator::Equals),
            Rule::NOT_EQUALS => Ok(Operator::NotEquals),
            Rule::GREATER_THAN => Ok(Operator::GreaterThan),
            Rule::LESS_THAN => Ok(Operator::LessThan),
            Rule::GREATER_EQUALS => Ok(Operator::GreaterEquals),
            Rule::LESS_EQUALS => Ok(Operator::LessEquals),
            Rule::BEFORE => Ok(Operator::Before),
            Rule::AFTER => Ok(Operator::After),
            Rule::BETWEEN => Ok(Operator::Between),
            Rule::IN => Ok(Operator::In),
            _ => Err(ParseError::UnexpectedToken(format!("Unexpected operator token: {:?}", pair.as_rule()))),
        }
    }
    
    fn parse_value(pair: Pair<Rule>) -> Result<Value, ParseError> {
        match pair.as_rule() {
            Rule::string_literal => {
                // 移除引号
                let content = pair.as_str();
                let content = &content[1..content.len() - 1];
                Ok(Value::String(content.to_string()))
            },
            Rule::number => {
                let num_str = pair.as_str();
                let num = num_str.parse::<f64>()
                    .map_err(|_| ParseError::ValueError(format!("Invalid number: {}", num_str)))?;
                Ok(Value::Number(num))
            },
            Rule::boolean => {
                let bool_str = pair.as_str().to_lowercase();
                let value = bool_str == "true";
                Ok(Value::Boolean(value))
            },
            Rule::date => {
                Ok(Value::Date(pair.as_str().to_string()))
            },
            Rule::datetime => {
                Ok(Value::DateTime(pair.as_str().to_string()))
            },
            Rule::enum_value => {
                // 枚举值是表示字符串值的标识符
                Ok(Value::EnumValue(pair.as_str().to_string()))
            },
            Rule::value_list => {
                let mut values = Vec::new();
                
                for value_pair in pair.into_inner() {
                    if value_pair.as_rule() != Rule::open_paren && 
                       value_pair.as_rule() != Rule::close_paren {
                        let value = Self::parse_value(value_pair)?;
                        values.push(value);
                    }
                }
                
                Ok(Value::List(values))
            },
            _ => Err(ParseError::UnexpectedToken(format!("Unexpected value token: {:?}", pair.as_rule()))),
        }
    }
}

// Tests for the parser
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_simple_condition() {
        let result = FilterParser::parse_query("field = \"value\"");
        assert!(result.is_ok());
        
        if let Ok(expr) = result {
            match expr {
                Expression::Condition { field, operator, value } => {
                    assert_eq!(field, "field");
                    assert_eq!(operator, Operator::Equals);
                    assert_eq!(value, Value::String("value".to_string()));
                },
                _ => panic!("Expected Condition expression"),
            }
        }
    }
    
    #[test]
    fn test_parse_numeric_condition() {
        let result = FilterParser::parse_query("count > 10");
        assert!(result.is_ok());
        
        if let Ok(expr) = result {
            match expr {
                Expression::Condition { field, operator, value } => {
                    assert_eq!(field, "count");
                    assert_eq!(operator, Operator::GreaterThan);
                    assert_eq!(value, Value::Number(10.0));
                },
                _ => panic!("Expected Condition expression"),
            }
        }
    }
    
    #[test]
    fn test_parse_logical_and() {
        let result = FilterParser::parse_query("name = \"John\" AND age >= 18");
        assert!(result.is_ok());
        
        if let Ok(expr) = result {
            match expr {
                Expression::And(left, right) => {
                    // Check left side
                    match *left {
                        Expression::Condition { field, operator, value } => {
                            assert_eq!(field, "name");
                            assert_eq!(operator, Operator::Equals);
                            assert_eq!(value, Value::String("John".to_string()));
                        },
                        _ => panic!("Expected Condition expression for left side"),
                    }
                    
                    // Check right side
                    match *right {
                        Expression::Condition { field, operator, value } => {
                            assert_eq!(field, "age");
                            assert_eq!(operator, Operator::GreaterEquals);
                            assert_eq!(value, Value::Number(18.0));
                        },
                        _ => panic!("Expected Condition expression for right side"),
                    }
                },
                _ => panic!("Expected AND expression"),
            }
        }
    }
    
    #[test]
    fn test_parse_logical_or() {
        let result = FilterParser::parse_query("status = \"active\" OR status = \"pending\"");
        assert!(result.is_ok());
        
        if let Ok(expr) = result {
            match expr {
                Expression::Or(left, right) => {
                    // Check left side
                    match *left {
                        Expression::Condition { field, operator, value } => {
                            assert_eq!(field, "status");
                            assert_eq!(operator, Operator::Equals);
                            assert_eq!(value, Value::String("active".to_string()));
                        },
                        _ => panic!("Expected Condition expression for left side"),
                    }
                    
                    // Check right side
                    match *right {
                        Expression::Condition { field, operator, value } => {
                            assert_eq!(field, "status");
                            assert_eq!(operator, Operator::Equals);
                            assert_eq!(value, Value::String("pending".to_string()));
                        },
                        _ => panic!("Expected Condition expression for right side"),
                    }
                },
                _ => panic!("Expected OR expression"),
            }
        }
    }
    
    #[test]
    fn test_parse_nested_expressions() {
        let result = FilterParser::parse_query("(name = \"John\" AND age > 30) OR status = \"VIP\"");
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_parse_not_expression() {
        let result = FilterParser::parse_query("NOT status = \"inactive\"");
        assert!(result.is_ok());
        
        if let Ok(expr) = result {
            match expr {
                Expression::Not(inner) => {
                    match *inner {
                        Expression::Condition { field, operator, value } => {
                            assert_eq!(field, "status");
                            assert_eq!(operator, Operator::Equals);
                            assert_eq!(value, Value::String("inactive".to_string()));
                        },
                        _ => panic!("Expected Condition expression inside NOT"),
                    }
                },
                _ => panic!("Expected NOT expression"),
            }
        }
    }
}