    #[test]
    fn classic_examples() {
        assert_eq!(length_of_longest_substring("abcabcbb"), 3);
        assert_eq!(length_of_longest_substring("pwwkew"), 3);
    }

    #[test]
    fn all_same_and_empty() {
        assert_eq!(length_of_longest_substring("bbbbb"), 1);
        assert_eq!(length_of_longest_substring(""), 0);
    }

    #[test]
    fn stale_entries_are_ignored() {
        assert_eq!(length_of_longest_substring("abba"), 2);
        assert_eq!(length_of_longest_substring("dvdf"), 3);
    }

    #[test]
    fn counts_chars_not_bytes() {
        assert_eq!(length_of_longest_substring("日本日"), 2);
        assert_eq!(length_of_longest_substring("héllo"), 3);
    }
