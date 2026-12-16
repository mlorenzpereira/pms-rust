    #[test]
    fn circle_area() {
        let a = Circle { radius: 2.0 }.area();
        assert!((a - 4.0 * std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn rectangle_area() {
        assert_eq!(Rectangle { width: 3.0, height: 4.0 }.area(), 12.0);
    }

    #[test]
    fn names() {
        assert_eq!(Circle { radius: 1.0 }.name(), "circle");
        assert_eq!(Rectangle { width: 1.0, height: 1.0 }.name(), "rectangle");
    }

    #[test]
    fn total_of_mixed_shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Circle { radius: 1.0 }),
            Box::new(Rectangle { width: 2.0, height: 5.0 }),
        ];
        assert!((total_area(&shapes) - (std::f64::consts::PI + 10.0)).abs() < 1e-9);
    }

    #[test]
    fn total_of_nothing_is_zero() {
        let shapes: Vec<Box<dyn Shape>> = Vec::new();
        assert_eq!(total_area(&shapes), 0.0);
    }
