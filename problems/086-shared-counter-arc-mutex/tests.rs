    #[test]
    fn counter_sums_all_increments() {
        assert_eq!(shared_counter(4, 1000), 4000);
    }

    #[test]
    fn counter_handles_zero_work() {
        assert_eq!(shared_counter(0, 5), 0);
        assert_eq!(shared_counter(3, 0), 0);
    }

    #[test]
    fn counts_words_case_insensitively() {
        let lines = vec!["The cat, the hat.".to_string(), "THE end".to_string()];
        let expected: HashMap<String, usize> = [("the", 3), ("cat", 1), ("hat", 1), ("end", 1)]
            .into_iter()
            .map(|(w, c)| (w.to_string(), c))
            .collect();
        assert_eq!(count_words_concurrent(&lines), expected);
    }

    #[test]
    fn empty_input_gives_empty_map() {
        assert!(count_words_concurrent(&[]).is_empty());
    }
