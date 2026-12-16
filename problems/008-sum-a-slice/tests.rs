    #[test]
    fn sums_values() {
        assert_eq!(sum(&[1, 2, 3]), 6);
        assert_eq!(sum(&[10]), 10);
    }

    #[test]
    fn empty_slice_is_zero() {
        assert_eq!(sum(&[]), 0);
    }

    #[test]
    fn negatives_cancel() {
        assert_eq!(sum(&[-1, 1]), 0);
        assert_eq!(sum(&[-4, -6]), -10);
    }

    #[test]
    fn sums_large_slice() {
        let v: Vec<i32> = (1..=100).collect();
        assert_eq!(sum(&v), 5050);
    }
