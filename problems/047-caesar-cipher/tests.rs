    #[test]
    fn encrypts_with_wrap_and_case() {
        assert_eq!(encrypt("Hello, World!", 3), "Khoor, Zruog!");
        assert_eq!(encrypt("xyz", 3), "abc");
    }

    #[test]
    fn decrypts_back() {
        assert_eq!(decrypt("Khoor, Zruog!", 3), "Hello, World!");
    }

    #[test]
    fn shift_larger_than_alphabet() {
        assert_eq!(encrypt("abc", 29), "def");
    }

    #[test]
    fn zero_shift_is_identity() {
        assert_eq!(encrypt("Rust 2024!", 0), "Rust 2024!");
    }

    #[test]
    fn round_trip_with_13() {
        assert_eq!(decrypt(&encrypt("Rust 2024!", 13), 13), "Rust 2024!");
    }
