    #[test]
    fn finds_middle_first_and_last() {
        let v = [1, 3, 5, 7, 9];
        assert_eq!(binary_search(&v, 5), Some(2));
        assert_eq!(binary_search(&v, 1), Some(0));
        assert_eq!(binary_search(&v, 9), Some(4));
    }

    #[test]
    fn missing_values_are_none() {
        let v = [1, 3, 5, 7, 9];
        assert_eq!(binary_search(&v, 4), None);
        assert_eq!(binary_search(&v, 100), None);
        assert_eq!(binary_search(&v, -1), None);
    }

    #[test]
    fn empty_slice() {
        assert_eq!(binary_search(&[], 3), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [1, 2, 2, 2, 3];
        let i = binary_search(&v, 2).expect("2 is present");
        assert_eq!(v[i], 2);
    }

    #[test]
    fn single_element() {
        assert_eq!(binary_search(&[42], 42), Some(0));
        assert_eq!(binary_search(&[42], 7), None);
    }
