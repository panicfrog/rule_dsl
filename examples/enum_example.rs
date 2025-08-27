use rule_dsl::{MetadataRegistry, MetadataType, parse, to_json};

// Define a struct with normal fields
struct Product {
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    price: f64,
    #[allow(dead_code)]
    quantity: i32,
    #[allow(dead_code)]
    status: String,
    #[allow(dead_code)]
    category: String,
}

// Manually implement the metadata methods
impl Product {
    pub fn get_metadata_fields() -> Vec<(&'static str, MetadataType)> {
        vec![
            ("name", MetadataType::String),
            ("price", MetadataType::Number),
            ("quantity", MetadataType::Number),
            ("status", MetadataType::Enum(vec![
                "active".to_string(),
                "inactive".to_string(),
                "discontinued".to_string(),
                "upcoming".to_string(),
            ])),
            ("category", MetadataType::Enum(vec![
                "electronics".to_string(),
                "clothing".to_string(),
                "books".to_string(),
                "food".to_string(),
                "toys".to_string(),
            ])),
        ]
    }
    
    pub fn get_metadata_name() -> &'static str {
        "Product"
    }
}

// Helper function to get all metadata (similar to what the macro would generate)
fn get_all_metadata() -> Vec<(String, Vec<(String, MetadataType)>)> {
    vec![
        (
            Product::get_metadata_name().to_string(),
            Product::get_metadata_fields().into_iter()
                .map(|(name, ty)| (name.to_string(), ty))
                .collect()
        )
    ]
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
    
    // Print the available enum values
    println!("Enum values for 'status': {:?}", registry.get_enum_values("status").unwrap_or_default());
    println!("Enum values for 'category': {:?}", registry.get_enum_values("category").unwrap_or_default());
    
    // Parse a query using enum values
    let query = "status = active AND category = electronics";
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
    
    // Try the IN operator with enum values
    let query_in = "category in (electronics, toys)";
    println!("\nQuery with IN operator: {}", query_in);
    
    match parse(query_in) {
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