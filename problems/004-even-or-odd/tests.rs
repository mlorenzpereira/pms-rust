    #[test]
    fn zero_is_even() {
        assert!(is_even(0));
    }

    #[test]
    fn positive_numbers() {
        assert!(is_even(2));
        assert!(is_even(1000));
        assert!(!is_even(7));
        assert!(!is_even(1));
    }

    #[test]
    fn negative_numbers() {
        assert!(is_even(-4));
        assert!(!is_even(-3));
    }

    #[test]
    fn odd_numbers_are_not_even() {
        for n in [1, 3, 5, 99] {
            assert!(!is_even(n));
        }
    }
