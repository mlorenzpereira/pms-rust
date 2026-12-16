    fn ours(s: &str, d: char) -> Vec<&str> {
        split_on(s, d).collect()
    }

    #[test]
    fn matches_std_split_basic() {
        assert_eq!(ours("a,b,,c", ','), "a,b,,c".split(',').collect::<Vec<_>>());
    }

    #[test]
    fn trailing_delimiter_yields_empty_last_piece() {
        assert_eq!(ours("a,", ','), vec!["a", ""]);
    }

    #[test]
    fn empty_input_yields_one_empty_piece() {
        assert_eq!(ours("", ','), vec![""]);
        assert_eq!(ours("", ','), "".split(',').collect::<Vec<_>>());
    }

    #[test]
    fn no_delimiter_yields_whole_string() {
        assert_eq!(ours("hello", ','), vec!["hello"]);
    }

    #[test]
    fn multibyte_delimiter() {
        assert_eq!(ours("a→b→→c", '→'), "a→b→→c".split('→').collect::<Vec<_>>());
    }

    #[test]
    fn is_lazy_and_works_with_adaptors() {
        let n = split_on("x y z", ' ').map(|s| s.len()).sum::<usize>();
        assert_eq!(n, 3);
    }
