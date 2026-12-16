    #[test]
    fn parses_simple_point() {
        assert_eq!(parse_point("3,4"), Ok(Point { x: 3, y: 4 }));
    }

    #[test]
    fn allows_whitespace_and_negatives() {
        assert_eq!(parse_point(" -1 , 2 "), Ok(Point { x: -1, y: 2 }));
    }

    #[test]
    fn missing_comma() {
        assert_eq!(parse_point("3"), Err(ParseError::MissingComma));
    }

    #[test]
    fn too_many_commas() {
        assert_eq!(parse_point("1,2,3"), Err(ParseError::TooManyParts));
    }

    #[test]
    fn invalid_number() {
        assert_eq!(parse_point("a,2"), Err(ParseError::InvalidNumber("a".to_string())));
        assert_eq!(parse_point("1,x"), Err(ParseError::InvalidNumber("x".to_string())));
    }

    #[test]
    fn errors_have_display_text() {
        assert!(!ParseError::MissingComma.to_string().is_empty());
        assert!(ParseError::InvalidNumber("q".into()).to_string().contains('q'));
    }
