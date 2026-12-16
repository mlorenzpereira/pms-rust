    fn v(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    #[test]
    fn add_components() {
        assert_eq!(v(1.0, 2.0) + v(3.0, 4.0), v(4.0, 6.0));
    }

    #[test]
    fn sub_components() {
        assert_eq!(v(5.0, 5.0) - v(1.0, 2.0), v(4.0, 3.0));
    }

    #[test]
    fn scale_by_float() {
        assert_eq!(v(1.5, 2.0) * 2.0, v(3.0, 4.0));
    }

    #[test]
    fn negate() {
        assert_eq!(-v(1.0, -2.0), v(-1.0, 2.0));
    }

    #[test]
    fn dot_product() {
        assert_eq!(v(1.0, 2.0).dot(v(3.0, 4.0)), 11.0);
    }

    #[test]
    fn operators_compose_and_keep_operands() {
        let a = v(1.0, 2.0);
        let b = v(3.0, 4.0);
        assert_eq!((a + b) * 2.0 - a, v(7.0, 10.0));
        assert_eq!(a + b, b + a);
        assert_eq!(a, v(1.0, 2.0));
    }
