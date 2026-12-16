    #[test]
    fn dot_product_basic() {
        assert_eq!(dot(&[1, 2, 3], &[4, 5, 6]), 32);
    }

    #[test]
    fn dot_uses_shorter_length_and_handles_empty() {
        assert_eq!(dot(&[1, 2], &[10, 20, 30]), 50);
        assert_eq!(dot(&[], &[1, 2]), 0);
    }

    #[test]
    fn pairwise_differences() {
        assert_eq!(pairwise_diffs(&[1, 4, 9, 16]), vec![3, 5, 7]);
        assert_eq!(pairwise_diffs(&[5]), Vec::<i32>::new());
    }

    #[test]
    fn chunk_sums_keep_short_tail() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
        assert_eq!(chunk_sums(&[1, 2, 3], 0), Vec::<i32>::new());
    }

    #[test]
    fn weighted_sum_uses_one_based_weights() {
        assert_eq!(weighted_sum(&[1, 2, 3]), 14);
        assert_eq!(weighted_sum(&[]), 0);
    }
