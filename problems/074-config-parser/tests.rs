    #[test]
    fn parses_simple_pairs() {
        let map = parse_config("name = app\nport = 8080").unwrap();
        assert_eq!(map.get("name").map(String::as_str), Some("app"));
        assert_eq!(map.get("port").map(String::as_str), Some("8080"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn skips_blank_lines_and_comments() {
        let map = parse_config("\n# a comment\n  # indented comment\nkey = v\n\n").unwrap();
        assert_eq!(map.len(), 1);
        assert_eq!(map["key"], "v");
    }

    #[test]
    fn value_may_contain_equals_sign() {
        let map = parse_config("url = http://x?a=b").unwrap();
        assert_eq!(map["url"], "http://x?a=b");
    }

    #[test]
    fn later_duplicate_key_wins() {
        let map = parse_config("mode = fast\nmode = safe").unwrap();
        assert_eq!(map["mode"], "safe");
    }

    #[test]
    fn missing_equals_reports_line_number() {
        let err = parse_config("a = 1\n\nbroken").unwrap_err();
        assert_eq!(err, "line 3: missing '='");
    }

    #[test]
    fn empty_key_is_an_error() {
        let err = parse_config("= 1").unwrap_err();
        assert_eq!(err, "line 1: empty key");
    }
