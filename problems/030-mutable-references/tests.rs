    #[test]
    fn appends_squares_of_original_elements() {
        let mut v = vec![1, 2, 3];
        append_squares(&mut v);
        assert_eq!(v, vec![1, 2, 3, 1, 4, 9]);
    }

    #[test]
    fn empty_vec_stays_empty() {
        let mut v: Vec<i32> = Vec::new();
        append_squares(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn negatives_square_to_positive() {
        let mut v = vec![-2];
        append_squares(&mut v);
        assert_eq!(v, vec![-2, 4]);
    }

    #[test]
    fn double_all_updates_in_place() {
        let mut v = vec![1, 2, 3];
        double_all(&mut v);
        assert_eq!(v, vec![2, 4, 6]);
        let mut a = [1, -1];
        double_all(&mut a);
        assert_eq!(a, [2, -2]);
    }
