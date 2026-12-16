    #[test]
    fn adds_with_carry() {
        assert_eq!(add_strings("123", "456"), "579");
        assert_eq!(add_strings("999", "1"), "1000");
    }

    #[test]
    fn adds_past_u64() {
        assert_eq!(add_strings("18446744073709551615", "1"), "18446744073709551616");
    }

    #[test]
    fn adds_zero_and_empty() {
        assert_eq!(add_strings("0", "0"), "0");
        assert_eq!(add_strings("", "42"), "42");
    }

    #[test]
    fn multiplies_small() {
        assert_eq!(multiply_strings("123", "456"), "56088");
        assert_eq!(multiply_strings("99", "99"), "9801");
        assert_eq!(multiply_strings("10", "10"), "100");
    }

    #[test]
    fn multiplies_by_zero() {
        assert_eq!(multiply_strings("0", "12345"), "0");
        assert_eq!(multiply_strings("", "7"), "0");
    }

    #[test]
    fn multiplies_past_u64() {
        assert_eq!(multiply_strings("4294967296", "4294967296"), "18446744073709551616");
    }
