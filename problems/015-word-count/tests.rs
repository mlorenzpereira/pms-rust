    #[test]
    fn simple_sentence() {
        assert_eq!(word_count("hello world"), 2);
        assert_eq!(word_count("one"), 1);
    }

    #[test]
    fn irregular_whitespace() {
        assert_eq!(word_count("  many   spaces\there\n"), 3);
    }

    #[test]
    fn empty_and_blank() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("   \n\t "), 0);
    }

    #[test]
    fn counts_tabs_and_newlines() {
        assert_eq!(word_count("a\tb\nc"), 3);
    }
