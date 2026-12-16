    #[test]
    fn distinct_values() {
        assert!(!has_duplicate(&[1, 2, 3]));
    }

    #[test]
    fn repeated_value() {
        assert!(has_duplicate(&[1, 2, 3, 1]));
    }

    #[test]
    fn empty_slice_has_no_duplicates() {
        assert!(!has_duplicate(&[]));
    }

    #[test]
    fn negative_duplicates() {
        assert!(has_duplicate(&[-1, 1, -1]));
        assert!(!has_duplicate(&[-1, 1]));
    }
