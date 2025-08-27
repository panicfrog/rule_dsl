use rule_dsl::{MetadataRegistry, parse, to_json, generate_sample_schema_json};
use std::fs;
use std::path::Path;

fn main() {
    println!("JSON Schema Example");
    println!("-----------------");
    
    // First, let's create a sample JSON Schema file if it doesn't exist
    let schema_file = "product_schema.json";
    if !Path::new(schema_file).exists() {
        let sample_json = generate_sample_schema_json();
        println!("Creating sample JSON Schema file: {}", schema_file);
        println!("Schema contents:\n{}", sample_json);
        fs::write(schema_file, sample_json).expect("Unable to write sample schema file");
        println!("Created sample JSON Schema file successfully");
    } else {
        println!("Using existing JSON Schema file: {}", schema_file);
        let content = fs::read_to_string(schema_file).expect("Unable to read schema file");
        println!("Schema contents:\n{}", content);
    }
    
    // Now, let's load the schema
    let mut registry = MetadataRegistry::new();
    match registry.load_from_schema_file(schema_file) {
        Ok(_) => println!("\nSuccessfully loaded JSON Schema from file"),
        Err(e) => {
            eprintln!("Error loading schema: {}", e);
            return;
        }
    }
    
    // Print available enum values for status and category
    println!("\nEnum values for 'status': {:?}", registry.get_enum_values("status").unwrap_or_default());
    println!("Enum values for 'category': {:?}", registry.get_enum_values("category").unwrap_or_default());
    
    // Try parsing queries with enum values
    let queries = [
        "status = active",
        "category in (electronics, toys)",
        "price > 100 AND category = electronics",
        "name contains \"Phone\" AND status != discontinued",
        "created_at after \"2023-01-01T00:00:00\" OR is_featured = true"
    ];
    
    for query in &queries {
        println!("\nParsing query: {}", query);
        
        match parse(query) {
            Ok(expr) => {
                println!("Successfully parsed!");
                
                // Convert to JSON
                match to_json(&expr) {
                    Ok(json) => println!("JSON:\n{}", json),
                    Err(e) => eprintln!("Error converting to JSON: {}", e),
                }
            },
            Err(e) => {
                eprintln!("Failed to parse query: {}", e);
            }
        }
    }
    
    // Try with an invalid schema with a nested property
    println!("\nTesting schema validation with nested property (should fail):");
    let invalid_schema = r#"{
        "title": "InvalidModel",
        "type": "object",
        "properties": {
            "user.name": {
                "type": "string",
                "description": "User name (nested, not supported)"
            }
        }
    }"#;
    
    match registry.load_from_schema_str(invalid_schema) {
        Ok(_) => println!("Schema loaded (unexpected)"),
        Err(e) => println!("Expected error: {}", e),
    }
    
    println!("\nExample completed.");
}