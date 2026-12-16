    #[test]
    fn counts_repeated_letters() {
        let m = char_freq("hello");
        assert_eq!(m[&'l'], 2);
        assert_eq!(m[&'h'], 1);
        assert_eq!(m.len(), 4);
    }

    #[test]
    fn empty_string_gives_empty_map() {
        assert!(char_freq("").is_empty());
    }

    #[test]
    fn counting_is_case_sensitive() {
        let m = char_freq("Aa");
        assert_eq!(m[&'A'], 1);
        assert_eq!(m[&'a'], 1);
    }

    #[test]
    fn spaces_are_counted() {
        assert_eq!(char_freq("a  a")[&' '], 2);
    }
