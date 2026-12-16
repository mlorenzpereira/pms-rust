    #[test]
    fn area_and_perimeter() {
        let r = Rectangle::new(3, 4);
        assert_eq!(r.area(), 12);
        assert_eq!(r.perimeter(), 14);
    }

    #[test]
    fn square_detection() {
        assert!(Rectangle::new(4, 4).is_square());
        assert!(!Rectangle::new(3, 4).is_square());
    }

    #[test]
    fn can_hold_smaller_rectangle() {
        assert!(Rectangle::new(5, 5).can_hold(&Rectangle::new(3, 4)));
        assert!(!Rectangle::new(3, 4).can_hold(&Rectangle::new(5, 5)));
    }

    #[test]
    fn cannot_hold_when_only_one_dimension_is_larger() {
        assert!(!Rectangle::new(10, 2).can_hold(&Rectangle::new(3, 3)));
    }
