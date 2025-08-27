use crate::macros::MetadataType;
use crate::metadata::MetadataField;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// JSON Schema操作的特定错误类型
#[derive(Error, Debug)]
pub enum SchemaError {
    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),
    
    #[error("JSON parsing error: {0}")]
    JsonParse(#[from] serde_json::Error),
    
    #[error("Schema validation error: {0}")]
    Validation(String),
    
    #[error("Nested property found: {0}")]
    NestedProperty(String),
    
    #[error("Invalid schema: {0}")]
    InvalidSchema(String),
    
    #[error("Missing required property: {0}")]
    MissingProperty(String),
}

/// 用于从JSON Schema定义加载元数据的模式加载器
pub struct SchemaLoader;

impl SchemaLoader {
    /// 创建新的模式加载器
    pub fn new() -> Result<Self, SchemaError> {
        Ok(Self)
    }
    
    /// 从JSON文件加载模式
    pub fn from_file<P: AsRef<Path>>(&self, path: P) -> Result<HashMap<String, Vec<MetadataField>>, SchemaError> {
        let schema_str = fs::read_to_string(path)?;
        self.from_str(&schema_str)
    }
    
    /// 从JSON字符串加载模式
    pub fn from_str(&self, schema_str: &str) -> Result<HashMap<String, Vec<MetadataField>>, SchemaError> {
        // 解析模式字符串
        let schema: Value = serde_json::from_str(schema_str)?;
        
        // 基本验证 - 它必须是一个对象
        if !schema.is_object() {
            return Err(SchemaError::InvalidSchema("Schema must be a JSON object".into()));
        }
        
        // 检查嵌套属性并提取元数据
        self.extract_metadata(&schema)
    }
    
    /// 从JSON Schema对象中提取元数据
    fn extract_metadata(&self, schema: &Value) -> Result<HashMap<String, Vec<MetadataField>>, SchemaError> {
        let mut metadata = HashMap::new();
        
        // 模式应该是一个带有属性的对象
        if let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) {
            // 每个属性都是一个字段
            let mut fields = Vec::new();
            
            for (name, property_schema) in properties {
                // 检查嵌套属性
                if name.contains('.') {
                    return Err(SchemaError::NestedProperty(format!(
                        "Nested property not supported: '{}'",
                        name
                    )));
                }
                
                // 提取类型信息
                let field_type = self.extract_field_type(property_schema)?;
                
                // 提取描述
                let description = property_schema
                    .get("description")
                    .and_then(|d| d.as_str())
                    .map(|s| s.to_string());
                
                fields.push(MetadataField {
                    name: name.clone(),
                    field_type,
                    description,
                });
            }
            
            // 使用模式标题作为模型名称，或默认为"default"
            let model_name = schema
                .get("title")
                .and_then(|t| t.as_str())
                .unwrap_or("default")
                .to_string();
            
            metadata.insert(model_name, fields);
        } else {
            return Err(SchemaError::MissingProperty(
                "Schema must have a 'properties' object".into()
            ));
        }
        
        Ok(metadata)
    }
    
    /// 从属性模式中提取字段类型
    fn extract_field_type(&self, property: &Value) -> Result<MetadataType, SchemaError> {
        // 获取属性的类型
        let type_value = property.get("type").ok_or_else(|| {
            SchemaError::MissingProperty("Property must have a 'type' field".into())
        })?;
        
        let type_str = match type_value {
            Value::String(s) => s.as_str(),
            Value::Array(arr) => {
                // 处理类型数组，如 ["string", "null"]
                if arr.is_empty() {
                    return Err(SchemaError::InvalidSchema("Empty type array".into()));
                }
                
                if let Some(Value::String(first_type)) = arr.first() {
                    first_type.as_str()
                } else {
                    return Err(SchemaError::InvalidSchema("First type in array must be a string".into()));
                }
            }
            _ => return Err(SchemaError::InvalidSchema("Type must be a string or array".into())),
        };
        
        match type_str {
            "string" => {
                // 检查是否为枚举（有枚举值）
                if let Some(enum_values) = property.get("enum") {
                    if let Some(values) = enum_values.as_array() {
                        let string_values: Result<Vec<String>, SchemaError> = values
                            .iter()
                            .map(|v| {
                                if let Some(s) = v.as_str() {
                                    Ok(s.to_string())
                                } else {
                                    Err(SchemaError::InvalidSchema("Enum values must be strings".into()))
                                }
                            })
                            .collect();
                        
                        return Ok(MetadataType::Enum(string_values?));
                    }
                }
                
                // 检查日期/时间格式
                if let Some(format) = property.get("format").and_then(|f| f.as_str()) {
                    match format {
                        "date" => return Ok(MetadataType::Date),
                        "date-time" => return Ok(MetadataType::DateTime),
                        _ => {}
                    }
                }
                
                Ok(MetadataType::String)
            }
            "number" | "integer" => Ok(MetadataType::Number),
            "boolean" => Ok(MetadataType::Boolean),
            _ => Err(SchemaError::InvalidSchema(format!("Unsupported type: {}", type_str))),
        }
    }
}

/// 为产品模型生成示例JSON Schema
pub fn generate_sample_schema_json() -> String {
    r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Product",
  "type": "object",
  "properties": {
    "name": {
      "type": "string",
      "description": "The product name"
    },
    "price": {
      "type": "number",
      "description": "The product price"
    },
    "quantity": {
      "type": "integer",
      "description": "The product quantity in stock"
    },
    "status": {
      "type": "string",
      "enum": ["active", "inactive", "discontinued", "upcoming"],
      "description": "The product status"
    },
    "category": {
      "type": "string",
      "enum": ["electronics", "clothing", "books", "food", "toys"],
      "description": "The product category"
    },
    "created_at": {
      "type": "string",
      "format": "date-time",
      "description": "When the product was created"
    },
    "expiration_date": {
      "type": "string",
      "format": "date",
      "description": "Product expiration date"
    },
    "is_featured": {
      "type": "boolean",
      "description": "Whether the product is featured"
    }
  },
  "required": ["name", "price", "status", "category"]
}"#.to_string()
}