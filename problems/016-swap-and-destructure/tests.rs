    #[test]
    fn swaps_mixed_types() {
        assert_eq!(swap((1, "a")), ("a", 1));
        assert_eq!(swap(("x", 2.5)), (2.5, "x"));
    }

    #[test]
    fn swap_twice_is_identity() {
        assert_eq!(swap(swap((7, true))), (7, true));
    }

    #[test]
    fn min_and_max() {
        assert_eq!(min_max(&[3, 1, 4, 1, 5]), Some((1, 5)));
        assert_eq!(min_max(&[-2, -9, -4]), Some((-9, -2)));
    }

    #[test]
    fn single_and_empty() {
        assert_eq!(min_max(&[7]), Some((7, 7)));
        assert_eq!(min_max(&[]), None);
    }
