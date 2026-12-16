    #[test]
    fn picks_longest_word() {
        assert_eq!(longest_word("the quick brown fox"), "quick");
    }

    #[test]
    fn ties_return_first() {
        assert_eq!(longest_word("ab cd"), "ab");
    }

    #[test]
    fn no_words_is_empty() {
        assert_eq!(longest_word(""), "");
        assert_eq!(longest_word("   "), "");
    }

    #[test]
    fn punctuation_is_kept() {
        assert_eq!(longest_word("hi there!"), "there!");
    }
