    #[test]
    fn divides_evenly() {
        assert_eq!(safe_div(10, 2), Some(5));
    }

    #[test]
    fn truncates_toward_zero() {
        assert_eq!(safe_div(7, 2), Some(3));
        assert_eq!(safe_div(-7, 2), Some(-3));
    }

    #[test]
    fn zero_divisor_is_none() {
        assert_eq!(safe_div(7, 0), None);
        assert_eq!(safe_div(0, 0), None);
    }

    #[test]
    fn overflow_is_none() {
        assert_eq!(safe_div(i32::MIN, -1), None);
    }
