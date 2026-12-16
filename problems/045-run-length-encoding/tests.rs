    #[test]
    fn basic_runs() {
        assert_eq!(encode("aaabcc"), "3a1b2c");
    }

    #[test]
    fn empty_string() {
        assert_eq!(encode(""), "");
    }

    #[test]
    fn no_repeats() {
        assert_eq!(encode("abc"), "1a1b1c");
    }

    #[test]
    fn long_run_has_multiple_digits() {
        assert_eq!(encode("zzzzzzzzzzzz"), "12z");
    }
