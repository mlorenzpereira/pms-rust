    #[test]
    fn largest_in_each_position() {
        assert_eq!(max3(3, 2, 1), 3);
        assert_eq!(max3(1, 3, 2), 3);
        assert_eq!(max3(1, 2, 3), 3);
    }

    #[test]
    fn all_negative() {
        assert_eq!(max3(-1, -5, -2), -1);
    }

    #[test]
    fn all_equal() {
        assert_eq!(max3(7, 7, 7), 7);
    }

    #[test]
    fn order_does_not_matter() {
        assert_eq!(max3(2, 9, 4), max3(9, 4, 2));
    }
