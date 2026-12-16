    #[test]
    fn digit_sum_basic() {
        assert_eq!(digit_sum(12345), 15);
        assert_eq!(digit_sum(999), 27);
    }

    #[test]
    fn digit_sum_of_zero() {
        assert_eq!(digit_sum(0), 0);
    }

    #[test]
    fn digital_root_reduces_to_one_digit() {
        assert_eq!(digital_root(9875), 2);
        assert_eq!(digital_root(138), 3);
    }

    #[test]
    fn digital_root_of_single_digit_is_itself() {
        assert_eq!(digital_root(7), 7);
        assert_eq!(digital_root(0), 0);
    }
