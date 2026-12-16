    #[test]
    fn adds_small_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn handles_negatives() {
        assert_eq!(add(-5, 5), 0);
        assert_eq!(add(-7, -8), -15);
    }

    #[test]
    fn does_not_overflow_i32() {
        assert_eq!(add(i32::MAX, 1), 2147483648i64);
        assert_eq!(add(i32::MIN, i32::MIN), -4294967296i64);
    }

    #[test]
    fn adds_zero() {
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(0, 42), 42);
    }
