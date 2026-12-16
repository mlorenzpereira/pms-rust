    #[test]
    fn capitalizes_simple_words() {
        assert_eq!(capitalize("hello world"), "Hello World");
    }

    #[test]
    fn lowercases_the_rest_of_each_word() {
        assert_eq!(capitalize("rUST is FUN"), "Rust Is Fun");
    }

    #[test]
    fn empty_string_stays_empty() {
        assert_eq!(capitalize(""), "");
    }

    #[test]
    fn preserves_extra_spaces() {
        assert_eq!(capitalize("  a  b "), "  A  B ");
    }

    #[test]
    fn handles_non_ascii() {
        assert_eq!(capitalize("élan vital"), "Élan Vital");
    }
