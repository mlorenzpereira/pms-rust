    #[test]
    fn parses_plain_number() {
        assert_eq!(parse_age("42"), Ok(42));
    }

    #[test]
    fn trims_whitespace() {
        assert_eq!(parse_age("  7 "), Ok(7));
    }

    #[test]
    fn rejects_non_numbers() {
        assert_eq!(parse_age("abc"), Err("not a number".to_string()));
        assert_eq!(parse_age(""), Err("not a number".to_string()));
    }

    #[test]
    fn rejects_out_of_range() {
        assert_eq!(parse_age("-1"), Err("out of range".to_string()));
        assert_eq!(parse_age("151"), Err("out of range".to_string()));
    }

    #[test]
    fn boundaries_are_accepted() {
        assert_eq!(parse_age("0"), Ok(0));
        assert_eq!(parse_age("150"), Ok(150));
    }
