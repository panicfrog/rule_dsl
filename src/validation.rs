use crate::metadata::MetadataRegistry;
use crate::parser::Expression;

/// 语义错误
#[derive(Debug, Clone)]
pub struct SemanticError {
    pub message: String,
}

/// 校验表达式中用到的字段是否都在注册表中
pub fn validate_fields(expr: &Expression, registry: &MetadataRegistry) -> Vec<SemanticError> {
    let mut errors = Vec::new();
    visit(expr, registry, &mut errors);
    errors
}

fn visit(expr: &Expression, registry: &MetadataRegistry, errors: &mut Vec<SemanticError>) {
    match expr {
        Expression::Condition { field, .. } => {
            if !registry.is_valid_field(field) {
                errors.push(SemanticError {
                    message: format!("Unknown field '{}'. Please use a registered field.", field),
                });
            }
        }
        Expression::And(l, r) | Expression::Or(l, r) => {
            visit(l, registry, errors);
            visit(r, registry, errors);
        }
        Expression::Not(inner) => visit(inner, registry, errors),
    }
}
