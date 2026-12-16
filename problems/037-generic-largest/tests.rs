    #[test]
    fn integers() {
        assert_eq!(largest(&[3, 9, 2]), Some(9));
    }

    #[test]
    fn negative_integers() {
        assert_eq!(largest(&[-5, -1, -9]), Some(-1));
    }

    #[test]
    fn floats() {
        assert_eq!(largest(&[1.5, -2.0, 0.3]), Some(1.5));
    }

    #[test]
    fn chars() {
        assert_eq!(largest(&['r', 'u', 's', 't']), Some('u'));
    }

    #[test]
    fn empty_is_none() {
        let empty: [i32; 0] = [];
        assert_eq!(largest(&empty), None);
    }
