    #[test]
    fn keeps_even_values() {
        assert_eq!(evens(vec![1, 2, 3, 4]), vec![2, 4]);
    }

    #[test]
    fn keeps_negative_evens_in_order() {
        assert_eq!(evens(vec![-2, 0, 5]), vec![-2, 0]);
    }

    #[test]
    fn no_evens_and_empty() {
        assert_eq!(evens(vec![1, 3]), Vec::<i32>::new());
        assert_eq!(evens(vec![]), Vec::<i32>::new());
    }

    #[test]
    fn keeps_all_when_all_even() {
        assert_eq!(evens(vec![2, 4, 6]), vec![2, 4, 6]);
    }
