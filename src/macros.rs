/// 用于字段定义的元数据类型定义
#[derive(Debug, Clone)]
pub enum MetadataType {
    /// 常规字符串类型
    String,
    /// 数值类型（整数和浮点数）
    Number,
    /// 布尔类型
    Boolean,
    /// 日期类型 (YYYY-MM-DD)
    Date,
    /// 日期时间类型 (YYYY-MM-DD HH:MM:SS)
    DateTime,
    /// 字符串值的枚举
    Enum(Vec<String>),
}

/// 为DSL解析器注册元数据
#[macro_export]
macro_rules! register_metadata {
    ($($type:ty),*) => {
        pub fn get_all_metadata() -> Vec<(String, Vec<(String, MetadataType)>)> {
            vec![
                $((
                    <$type>::get_metadata_name().to_string(),
                    <$type>::get_metadata_fields().into_iter()
                        .map(|(name, ty)| (name.to_string(), ty))
                        .collect()
                )),*
            ]
        }
    }
}

/// 为结构体定义元数据
#[macro_export]
macro_rules! define_metadata {
    (
        $(#[$struct_meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_meta:meta])*
                $vis:vis $field_name:ident: $field_type:ty $(= $default:expr)?,
            )*
        }
    ) => {
        $(#[$struct_meta])*
        pub struct $name {
            $(
                $(#[$field_meta])*
                $vis $field_name: $field_type $(= $default)?,
            )*
        }
        
        impl $name {
            pub fn get_metadata_fields() -> Vec<(&'static str, $crate::MetadataType)> {
                vec![
                    $(
                        (stringify!($field_name), $crate::get_metadata_type::<$field_type>()),
                    )*
                ]
            }
            
            pub fn get_metadata_name() -> &'static str {
                stringify!($name)
            }
        }
    };

    // 枚举字段的特殊语法
    (
        $(#[$struct_meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_meta:meta])*
                $vis:vis $field_name:ident: $field_type:ty $(= $default:expr)?,
            )*
            
            #[enum_values]
            $(
                $(#[$enum_field_meta:meta])*
                $enum_vis:vis $enum_field_name:ident: $enum_values:expr,
            )+
        }
    ) => {
        $(#[$struct_meta])*
        pub struct $name {
            $(
                $(#[$field_meta])*
                $vis $field_name: $field_type $(= $default)?,
            )*
            $(
                $(#[$enum_field_meta])*
                $enum_vis $enum_field_name: String,
            )+
        }
        
        impl $name {
            pub fn get_metadata_fields() -> Vec<(&'static str, $crate::MetadataType)> {
                vec![
                    $(
                        (stringify!($field_name), $crate::get_metadata_type::<$field_type>()),
                    )*
                    $(
                        (stringify!($enum_field_name), $crate::MetadataType::Enum($enum_values.iter().map(|s| s.to_string()).collect())),
                    )+
                ]
            }
            
            pub fn get_metadata_name() -> &'static str {
                stringify!($name)
            }
        }
    };
}

/// 从Rust类型获取元数据类型的辅助函数
#[doc(hidden)]
pub fn get_metadata_type<T: 'static>() -> MetadataType {
    use std::any::TypeId;
    
    let type_id = TypeId::of::<T>();
    
    if type_id == TypeId::of::<String>() || type_id == TypeId::of::<&str>() {
        MetadataType::String
    } else if type_id == TypeId::of::<f32>() || type_id == TypeId::of::<f64>() ||
              type_id == TypeId::of::<i32>() || type_id == TypeId::of::<i64>() ||
              type_id == TypeId::of::<u32>() || type_id == TypeId::of::<u64>() {
        MetadataType::Number
    } else if type_id == TypeId::of::<bool>() {
        MetadataType::Boolean
    } else {
        // 未知类型默认为字符串
        MetadataType::String
    }
}