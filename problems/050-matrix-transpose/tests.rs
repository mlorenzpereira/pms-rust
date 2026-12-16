    #[test]
    fn two_by_three() {
        let m = vec![vec![1, 2, 3], vec![4, 5, 6]];
        assert_eq!(transpose(&m), vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
    }

    #[test]
    fn empty_matrix() {
        let m: Vec<Vec<i32>> = Vec::new();
        assert_eq!(transpose(&m), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn single_element() {
        assert_eq!(transpose(&[vec![7]]), vec![vec![7]]);
    }

    #[test]
    fn works_for_strings() {
        let m = vec![vec!["a".to_string(), "b".to_string()]];
        assert_eq!(transpose(&m), vec![vec!["a".to_string()], vec!["b".to_string()]]);
    }

    #[test]
    fn transpose_twice_is_identity() {
        let m = vec![vec![1, 2], vec![3, 4], vec![5, 6]];
        assert_eq!(transpose(&transpose(&m)), m);
    }
