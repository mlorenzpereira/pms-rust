    #[test]
    fn simple_pairs() {
        assert!(is_valid("()"));
        assert!(is_valid("[]"));
        assert!(is_valid("{}"));
    }

    #[test]
    fn nested_and_mixed() {
        assert!(is_valid("([]{})"));
        assert!(is_valid("{[()()]}"));
    }

    #[test]
    fn mismatched_types() {
        assert!(!is_valid("(]"));
        assert!(!is_valid("([)]"));
    }

    #[test]
    fn unbalanced() {
        assert!(!is_valid("(("));
        assert!(!is_valid(")("));
    }

    #[test]
    fn empty_is_valid() {
        assert!(is_valid(""));
    }
