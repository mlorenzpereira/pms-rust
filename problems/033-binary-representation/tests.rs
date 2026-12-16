    #[test]
    fn binary_of_numbers() {
        assert_eq!(to_binary(5), "101");
        assert_eq!(to_binary(0), "0");
    }

    #[test]
    fn parses_binary() {
        assert_eq!(from_binary("1010"), Some(10));
        assert_eq!(from_binary("102"), None);
        assert_eq!(from_binary(""), None);
    }

    #[test]
    fn round_trip() {
        for n in [0u32, 1, 7, 255, 1024] {
            assert_eq!(from_binary(&to_binary(n)), Some(n));
        }
    }

    #[test]
    fn hex_is_lowercase() {
        assert_eq!(to_hex(255), "ff");
        assert_eq!(to_hex(4096), "1000");
    }

    #[test]
    fn byte_is_padded_to_eight_digits() {
        assert_eq!(byte_to_binary(5), "00000101");
        assert_eq!(byte_to_binary(255), "11111111");
    }
