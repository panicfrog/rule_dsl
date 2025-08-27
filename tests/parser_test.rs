use rule_dsl::{parse, Expression, Operator, Value};

#[test]
fn test_simple_query() {
    let result = parse("name = \"John\"");
    println!("Result: {:?}", result);
    assert!(result.is_ok());
}

#[test]
fn test_and_query() {
    let result = parse("name = \"John\" AND age >= 18");
    println!("Result: {:?}", result);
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