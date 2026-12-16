    #[test]
    fn interleaved() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn one_side_empty() {
        assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
    }

    #[test]
    fn keeps_duplicates() {
        assert_eq!(merge(&[1, 1], &[1]), vec![1, 1, 1]);
    }

    #[test]
    fn both_empty() {
        assert_eq!(merge(&[], &[]), Vec::<i32>::new());
    }

    #[test]
    fn negatives_and_uneven_lengths() {
        assert_eq!(merge(&[-3, 0], &[-5, 2, 7]), vec![-5, -3, 0, 2, 7]);
    }
