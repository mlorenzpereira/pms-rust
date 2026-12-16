    #[test]
    fn classic_examples() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("flaw", "lawn"), 2);
        assert_eq!(levenshtein("intention", "execution"), 5);
    }

    #[test]
    fn empty_strings() {
        assert_eq!(levenshtein("", ""), 0);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("abc", ""), 3);
    }

    #[test]
    fn identical_strings_are_zero() {
        assert_eq!(levenshtein("rust", "rust"), 0);
    }

    #[test]
    fn counts_unicode_chars_not_bytes() {
        assert_eq!(levenshtein("héllo", "hello"), 1);
    }
