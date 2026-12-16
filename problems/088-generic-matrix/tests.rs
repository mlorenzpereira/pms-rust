    #[test]
    fn multiplies_rectangular_matrices() {
        let a = Matrix::new(2, 3, vec![1, 2, 3, 4, 5, 6]).unwrap();
        let b = Matrix::new(3, 2, vec![7, 8, 9, 10, 11, 12]).unwrap();
        let expected = Matrix::new(2, 2, vec![58, 64, 139, 154]).unwrap();
        assert_eq!(a.multiply(&b).unwrap(), expected);
    }

    #[test]
    fn mul_operator_matches_multiply() {
        let a = Matrix::new(2, 3, vec![1, 2, 3, 4, 5, 6]).unwrap();
        let b = Matrix::new(3, 2, vec![7, 8, 9, 10, 11, 12]).unwrap();
        assert_eq!(a * b, Matrix::new(2, 2, vec![58, 64, 139, 154]).unwrap());
    }

    #[test]
    fn shape_mismatch_is_an_error() {
        let a = Matrix::new(2, 3, vec![1, 2, 3, 4, 5, 6]).unwrap();
        assert!(a.multiply(&a).is_err());
    }

    #[test]
    fn new_rejects_wrong_length() {
        assert!(Matrix::new(2, 2, vec![1, 2, 3]).is_err());
    }

    #[test]
    fn get_is_bounds_checked() {
        let a = Matrix::new(2, 3, vec![1, 2, 3, 4, 5, 6]).unwrap();
        assert_eq!(a.get(1, 2), Some(&6));
        assert_eq!(a.get(2, 0), None);
        assert_eq!(a.get(0, 3), None);
    }

    #[test]
    fn works_with_floats() {
        let id = Matrix::new(2, 2, vec![1.0, 0.0, 0.0, 1.0]).unwrap();
        let m = Matrix::new(2, 2, vec![2.5, 3.0, 4.0, -1.0]).unwrap();
        assert_eq!(id.multiply(&m).unwrap(), m);
    }
