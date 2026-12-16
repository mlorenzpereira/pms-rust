    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn celsius_to_fahrenheit() {
        assert!(close(c_to_f(100.0), 212.0));
        assert!(close(c_to_f(0.0), 32.0));
        assert!(close(c_to_f(-40.0), -40.0));
    }

    #[test]
    fn fahrenheit_to_celsius() {
        assert!(close(f_to_c(32.0), 0.0));
        assert!(close(f_to_c(212.0), 100.0));
        assert!(close(f_to_c(-40.0), -40.0));
    }

    #[test]
    fn rounded_conversion_returns_integer() {
        assert_eq!(c_to_f_rounded(37.0), 99);
        assert_eq!(c_to_f_rounded(-40.0), -40);
        assert_eq!(c_to_f_rounded(0.0), 32);
    }

    #[test]
    fn round_trip_preserves_value() {
        assert!(close(f_to_c(c_to_f(25.0)), 25.0));
    }
