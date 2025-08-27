use rule_dsl::{MetadataRegistry, MetadataType, define_metadata, parse, to_json};

// Use the macro to define a struct with metadata
define_metadata! {
    pub struct User {
        pub name: String,
        pub age: u32,
        pub email: String,
        pub active: bool,
        pub created_at: String,
    }
}

// Use the register_metadata macro
rule_dsl::register_metadata! {
    User
}

fn main() {
    // Create metadata registry
    let mut registry = MetadataRegistry::new();

    // Register fields from our models
    for (model_name, fields) in get_all_metadata() {
        let fields_as_str: Vec<(&str, MetadataType)> = fields
            .iter()
            .map(|(name, ty)| (name.as_str(), ty.clone()))
            .collect();
        registry.register_from_tuples(&model_name, fields_as_str);
    }

    // Now we can use our registered metadata in queries
    let query = r#"name contains "doe" AND age >= 18 AND active = true"#;
    println!("Query: {}", query);

    match parse(query) {
        Ok(expr) => {
            println!("Successfully parsed!");

            // Convert to JSON
            if let Ok(json) = to_json(&expr) {
                println!("JSON: {}", json);
            }
        }
        Err(e) => {
            eprintln!("Failed to parse query: {}", e);
        }
    }
}
