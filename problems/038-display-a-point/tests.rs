    #[test]
    fn point_display() {
        assert_eq!(Point { x: 1, y: -2 }.to_string(), "(1, -2)");
    }

    #[test]
    fn line_display() {
        let l = Line { start: Point { x: 0, y: 0 }, end: Point { x: 3, y: 4 } };
        assert_eq!(format!("{}", l), "(0, 0) -> (3, 4)");
    }

    #[test]
    fn point_debug_is_derived() {
        assert_eq!(format!("{:?}", Point { x: 1, y: 2 }), "Point { x: 1, y: 2 }");
    }

    #[test]
    fn line_debug_is_derived() {
        let l = Line { start: Point { x: 0, y: 0 }, end: Point { x: 3, y: 4 } };
        assert_eq!(
            format!("{:?}", l),
            "Line { start: Point { x: 0, y: 0 }, end: Point { x: 3, y: 4 } }"
        );
    }
