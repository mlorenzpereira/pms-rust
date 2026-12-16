    #[test]
    fn gcd_of_two_numbers() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(17, 5), 1);
    }

    #[test]
    fn gcd_with_zero() {
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(7, 0), 7);
        assert_eq!(gcd(0, 0), 0);
    }

    #[test]
    fn lcm_basic_and_zero() {
        assert_eq!(lcm(4, 6), Some(12));
        assert_eq!(lcm(0, 3), Some(0));
    }

    #[test]
    fn lcm_overflow_is_none() {
        assert_eq!(lcm(u64::MAX, 2), None);
    }

    #[test]
    fn gcd_of_slice() {
        assert_eq!(gcd_of(&[12, 18, 24]), Some(6));
        assert_eq!(gcd_of(&[5]), Some(5));
        assert_eq!(gcd_of(&[]), None);
    }
