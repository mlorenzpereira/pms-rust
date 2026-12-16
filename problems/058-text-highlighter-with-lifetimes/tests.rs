    #[test]
    fn first_sentence_stops_at_period() {
        assert_eq!(Excerpt::new("Hello world. Bye.").first_sentence(), "Hello world.");
    }

    #[test]
    fn first_sentence_handles_exclamation() {
        assert_eq!(Excerpt::new("Wow! Nice").first_sentence(), "Wow!");
    }

    #[test]
    fn first_sentence_without_terminator_is_whole_text() {
        assert_eq!(Excerpt::new("No punctuation").first_sentence(), "No punctuation");
        assert_eq!(Excerpt::new("").first_sentence(), "");
    }

    #[test]
    fn words_split_on_whitespace() {
        assert_eq!(Excerpt::new("  the quick  fox ").words(), vec!["the", "quick", "fox"]);
    }

    #[test]
    fn longer_picks_longer_and_prefers_first_on_tie() {
        assert_eq!(longer("abc", "de"), "abc");
        assert_eq!(longer("a", "bcd"), "bcd");
        assert_eq!(longer("ab", "cd"), "ab");
    }
