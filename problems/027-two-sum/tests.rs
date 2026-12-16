    #[test]
    fn finds_classic_pair() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
    }

    #[test]
    fn pair_not_at_start() {
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
    }

    #[test]
    fn no_pair_is_none() {
        assert_eq!(two_sum(&[1, 2, 3], 10), None);
    }

    #[test]
    fn duplicate_values_use_distinct_indices() {
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
        assert_eq!(two_sum(&[3, 3, 3], 6), Some((0, 1)));
    }
