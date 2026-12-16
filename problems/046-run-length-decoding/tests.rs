    #[test]
    fn basic_decode() {
        assert_eq!(decode("3a1b2c"), Ok("aaabcc".to_string()));
    }

    #[test]
    fn empty_decodes_to_empty() {
        assert_eq!(decode(""), Ok(String::new()));
    }

    #[test]
    fn multi_digit_count() {
        assert_eq!(decode("12z"), Ok("zzzzzzzzzzzz".to_string()));
    }

    #[test]
    fn round_trip_of_simple_input() {
        assert_eq!(decode("1a1b1c"), Ok("abc".to_string()));
    }

    #[test]
    fn malformed_input_is_err() {
        assert!(decode("a").is_err());
        assert!(decode("3").is_err());
        assert!(decode("0a").is_err());
    }
