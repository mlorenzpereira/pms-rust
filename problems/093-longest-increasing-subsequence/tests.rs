    #[test]
    fn classic_example() {
        assert_eq!(lis_length(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
    }

    #[test]
    fn duplicates_do_not_count_as_increasing() {
        assert_eq!(lis_length(&[2, 2, 2]), 1);
        assert_eq!(lis_length(&[0, 1, 0, 3, 2, 3]), 4);
    }

    #[test]
    fn empty_input() {
        assert_eq!(lis_length(&[]), 0);
    }

    #[test]
    fn strictly_increasing_and_decreasing() {
        assert_eq!(lis_length(&[1, 2, 3, 4, 5]), 5);
        assert_eq!(lis_length(&[5, 4, 3, 2, 1]), 1);
    }

    #[test]
    fn negative_numbers() {
        assert_eq!(lis_length(&[-5, -3, -4, -1, -2]), 3);
    }
