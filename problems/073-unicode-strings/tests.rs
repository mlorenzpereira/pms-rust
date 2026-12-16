    #[test]
    fn char_len_counts_characters_not_bytes() {
        assert_eq!(char_len("héllo"), 5);
        assert_eq!("héllo".len(), 6);
        assert_eq!(char_len("日本語"), 3);
    }

    #[test]
    fn char_len_counts_emoji_as_one() {
        assert_eq!(char_len("🦀🦀x"), 3);
        assert_eq!(char_len(""), 0);
    }

    #[test]
    fn truncate_never_splits_a_character() {
        assert_eq!(truncate_chars("héllo", 2), "hé");
        assert_eq!(truncate_chars("日本語", 1), "日");
    }

    #[test]
    fn truncate_edge_cases() {
        assert_eq!(truncate_chars("abc", 10), "abc");
        assert_eq!(truncate_chars("日本語", 0), "");
        assert_eq!(truncate_chars("", 3), "");
    }

    #[test]
    fn reverse_words_normalises_whitespace() {
        assert_eq!(reverse_words("  the quick  brown fox "), "fox brown quick the");
        assert_eq!(reverse_words("one"), "one");
        assert_eq!(reverse_words("   "), "");
    }
