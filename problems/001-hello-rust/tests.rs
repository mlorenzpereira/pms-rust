    #[test]
    fn greets_by_name() {
        assert_eq!(greet("Ferris"), "Hello, Ferris!");
    }

    #[test]
    fn empty_name_greets_world() {
        assert_eq!(greet(""), "Hello, world!");
    }

    #[test]
    fn keeps_spaces() {
        assert_eq!(greet("Rust Lang"), "Hello, Rust Lang!");
    }
