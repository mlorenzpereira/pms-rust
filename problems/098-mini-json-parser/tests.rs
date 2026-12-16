    use std::collections::HashMap;

    #[test]
    fn parses_literals() {
        assert_eq!(parse("null"), Ok(Value::Null));
        assert_eq!(parse("true"), Ok(Value::Bool(true)));
        assert_eq!(parse("  false  "), Ok(Value::Bool(false)));
    }

    #[test]
    fn parses_numbers() {
        assert_eq!(parse("-12.5e1"), Ok(Value::Number(-125.0)));
        assert_eq!(parse("0"), Ok(Value::Number(0.0)));
    }

    #[test]
    fn parses_strings_with_escapes() {
        assert_eq!(parse("\"a\\nb\""), Ok(Value::Str("a\nb".to_string())));
        assert_eq!(parse("\"say \\\"hi\\\"\""), Ok(Value::Str("say \"hi\"".to_string())));
    }

    #[test]
    fn parses_nested_arrays() {
        assert_eq!(
            parse("[1, 2, [true]]"),
            Ok(Value::Array(vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Array(vec![Value::Bool(true)]),
            ]))
        );
        assert_eq!(parse("[]"), Ok(Value::Array(vec![])));
    }

    #[test]
    fn parses_objects() {
        let mut m = HashMap::new();
        m.insert("a".to_string(), Value::Number(1.0));
        m.insert("b".to_string(), Value::Array(vec![Value::Null]));
        assert_eq!(parse("{\"a\": 1, \"b\": [null]}"), Ok(Value::Object(m)));
        assert_eq!(parse("  { }  "), Ok(Value::Object(HashMap::new())));
    }

    #[test]
    fn rejects_malformed_input() {
        assert!(parse("").is_err());
        assert!(parse("[1,]").is_err());
        assert!(parse("{\"a\" 1}").is_err());
        assert!(parse("tru").is_err());
        assert!(parse("\"open").is_err());
        assert!(parse("1 2").is_err());
        assert!(parse("{1: 2}").is_err());
    }
