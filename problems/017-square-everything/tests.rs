    #[test]
    fn squares_positive() {
        assert_eq!(squares(&[1, 2, 3]), vec![1, 4, 9]);
    }

    #[test]
    fn squares_negative() {
        assert_eq!(squares(&[-4]), vec![16]);
    }

    #[test]
    fn empty_input_gives_empty_output() {
        assert_eq!(squares(&[]), Vec::<i32>::new());
    }

    #[test]
    fn preserves_length_and_order() {
        let v = [5, -3, 0, 7];
        let out = squares(&v);
        assert_eq!(out.len(), v.len());
        assert_eq!(out, vec![25, 9, 0, 49]);
    }
