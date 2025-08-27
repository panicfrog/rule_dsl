use std::collections::HashMap;
use std::path::Path;
use crate::macros::MetadataType;
use crate::schema::SchemaError;

/// 用于DSL中的元数据字段注册表
#[derive(Debug, Default)]
pub struct MetadataRegistry {
    /// 模型名称到字段定义的映射
    models: HashMap<String, Vec<MetadataField>>,
}

/// 元数据字段定义
#[derive(Debug, Clone)]
pub struct MetadataField {
    /// 字段名
    pub name: String,
    /// 字段类型
    pub field_type: MetadataType,
    /// 可选描述
    pub description: Option<String>,
}

impl MetadataRegistry {
    /// 创建新的注册表
    pub fn new() -> Self {
        Self {
            models: HashMap::new(),
        }
    }
    
    /// 注册模型及其字段
    pub fn register_model(&mut self, model_name: impl Into<String>, fields: Vec<MetadataField>) {
        self.models.insert(model_name.into(), fields);
    }
    
    /// 从名称和类型的元组为模型注册字段
    pub fn register_from_tuples(&mut self, model_name: impl Into<String>, fields: Vec<(&str, MetadataType)>) {
        let fields = fields.into_iter()
            .map(|(name, field_type)| MetadataField {
                name: name.to_string(),
                field_type,
                description: None,
            })
            .collect();
        
        self.register_model(model_name, fields);
    }
    
    /// 从标准JSON Schema文件加载元数据
    pub fn load_from_schema_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), SchemaError> {
        let loader = crate::schema::SchemaLoader::new()?;
        let metadata = loader.from_file(path)?;
        
        for (model_name, fields) in metadata {
            self.register_model(model_name, fields);
        }
        
        Ok(())
    }
    
    /// 从标准JSON Schema字符串加载元数据
    pub fn load_from_schema_str(&mut self, schema_str: &str) -> Result<(), SchemaError> {
        let loader = crate::schema::SchemaLoader::new()?;
        let metadata = loader.from_str(schema_str)?;
        
        for (model_name, fields) in metadata {
            self.register_model(model_name, fields);
        }
        
        Ok(())
    }
    
    /// 获取模型的所有字段名
    pub fn get_field_names(&self, model_name: &str) -> Vec<String> {
        self.models.get(model_name)
            .map(|fields| fields.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default()
    }
    
    /// 获取特定字段的字段类型
    pub fn get_field_type(&self, model_name: &str, field_name: &str) -> Option<MetadataType> {
        self.models.get(model_name)
            .and_then(|fields| {
                fields.iter()
                    .find(|f| f.name == field_name)
                    .map(|f| f.field_type.clone())
            })
    }
    
    /// 检查字段是否存在于任何模型中
    pub fn is_valid_field(&self, field_name: &str) -> bool {
        self.models.values().any(|fields| {
            fields.iter().any(|f| f.name == field_name)
        })
    }
    
    /// 获取代码补全的字段建议
    pub fn get_field_suggestions(&self, partial: &str) -> Vec<String> {
        let mut suggestions = Vec::new();
        
        for fields in self.models.values() {
            for field in fields {
                if field.name.starts_with(partial) {
                    suggestions.push(field.name.clone());
                }
            }
        }
        
        // 去重并排序
        suggestions.sort();
        suggestions.dedup();
        
        suggestions
    }
    
    /// 根据字段类型获取操作符建议
    pub fn get_operator_suggestions(&self, field_name: &str) -> Vec<String> {
        // 在所有模型中查找字段类型
        for fields in self.models.values() {
            if let Some(field) = fields.iter().find(|f| f.name == field_name) {
                return match &field.field_type {
                    MetadataType::String => vec![
                        "=".to_string(),
                        "!=".to_string(),
                        "contains".to_string(),
                        "starts_with".to_string(),
                        "ends_with".to_string(),
                    ],
                    MetadataType::Number => vec![
                        "=".to_string(),
                        "!=".to_string(),
                        ">".to_string(),
                        ">=".to_string(),
                        "<".to_string(),
                        "<=".to_string(),
                    ],
                    MetadataType::Boolean => vec![
                        "=".to_string(),
                        "!=".to_string(),
                    ],
                    MetadataType::Date | MetadataType::DateTime => vec![
                        "=".to_string(),
                        "!=".to_string(),
                        "before".to_string(),
                        "after".to_string(),
                        "between".to_string(),
                    ],
                    MetadataType::Enum(_) => vec![
                        "=".to_string(),
                        "!=".to_string(),
                        "in".to_string(),
                    ],
                };
            }
        }
        
        // 如果字段未找到或类型未知，返回基本操作符
        vec!["=".to_string(), "!=".to_string()]
    }
    
    /// 获取字段的可能枚举值
    pub fn get_enum_values(&self, field_name: &str) -> Option<Vec<String>> {
        // 在所有模型中查找字段类型
        for fields in self.models.values() {
            if let Some(field) = fields.iter().find(|f| f.name == field_name) {
                if let MetadataType::Enum(values) = &field.field_type {
                    return Some(values.clone());
                }
            }
        }
        None
    }
}