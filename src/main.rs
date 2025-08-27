use rule_dsl::{
    MetadataRegistry, MetadataType, get_completions, parse, to_json, validate_semantics,
    validate_syntax,
};

fn main() {
    println!("Rule DSL Parser");

    // 创建元数据注册表
    let mut registry = MetadataRegistry::new();

    // 注册一些元数据字段
    registry.register_from_tuples(
        "User",
        vec![
            ("name", MetadataType::String),
            ("age", MetadataType::Number),
            ("email", MetadataType::String),
            ("active", MetadataType::Boolean),
            ("created_at", MetadataType::DateTime),
        ],
    );

    registry.register_from_tuples(
        "Product",
        vec![
            ("title", MetadataType::String),
            ("price", MetadataType::Number),
            ("stock", MetadataType::Number),
            ("categories", MetadataType::String),
            ("launch_date", MetadataType::Date),
        ],
    );

    // 测试查询解析
    let test_query = r#"name = "John" AND age > 30 OR (email contains ".com" AND active = true)"#;
    println!("\n解析查询: {}", test_query);

    match parse(test_query) {
        Ok(expr) => {
            println!("成功解析查询!");
            println!("表达式: {:?}", expr);

            // 转换为JSON
            match to_json(&expr) {
                Ok(json) => println!("JSON: {}", json),
                Err(e) => eprintln!("序列化为JSON时出错: {}", e),
            }
        }
        Err(e) => {
            eprintln!("解析查询失败: {}", e);
        }
    }

    // 测试语法检查
    let test_query_with_error = r#"name = "John" AND OR age > 30"#;
    println!("\n检查查询语法: {}", test_query_with_error);

    let errors = validate_syntax(test_query_with_error);
    if errors.is_empty() {
        println!("未发现语法错误。");
    } else {
        println!("发现语法错误:");
        for error in errors {
            println!(
                "  行 {}, 列 {}: {}",
                error.line, error.column, error.message
            );
        }
    }

    // 语义校验示例：未知字段
    let semantic_query = r#"unknownField = "x" OR name = "John""#;
    println!("\n语义校验: {}", semantic_query);
    match parse(semantic_query) {
        Ok(expr) => {
            let sem_errs = validate_semantics(&expr, &registry);
            if sem_errs.is_empty() {
                println!("语义校验通过。");
            } else {
                println!("语义错误:");
                for e in sem_errs {
                    println!("  - {}", e.message);
                }
            }
        }
        Err(e) => println!("解析失败（先修复语法）: {}", e),
    }

    // 测试代码补全
    let partial_query = "name = \"John\" AND a";
    let cursor_position = partial_query.len();
    println!(
        "\n获取查询补全建议: {} (光标位置 {})",
        partial_query, cursor_position
    );

    let suggestions = get_completions(partial_query, cursor_position, &registry);
    if suggestions.is_empty() {
        println!("未找到建议。");
    } else {
        println!("建议:");
        for suggestion in suggestions {
            if let Some(desc) = suggestion.description {
                println!("  {} - {}", suggestion.text, desc);
            } else {
                println!("  {}", suggestion.text);
            }
        }
    }

    // // 测试JSON输出
    // let simple_query = r#"name contains "doe""#;
    // println!("\n将简单查询转换为JSON: {}", simple_query);

    // match parse(simple_query) {
    //     Ok(expr) => {
    //         match to_json(&expr) {
    //             Ok(json) => println!("JSON: {}", json),
    //             Err(e) => eprintln!("序列化为JSON时出错: {}", e),
    //         }
    //     },
    //     Err(e) => {
    //         eprintln!("解析查询失败: {}", e);
    //     }
    // }
}
