    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn celsius_to_fahrenheit() {
        let f: Fahrenheit = Celsius(100.0).into();
        assert!(close(f.0, 212.0));
        assert!(close(Fahrenheit::from(Celsius(-40.0)).0, -40.0));
    }

    #[test]
    fn fahrenheit_to_celsius() {
        assert!(close(Celsius::from(Fahrenheit(32.0)).0, 0.0));
        assert!(close(Celsius::from(Fahrenheit(212.0)).0, 100.0));
    }

    #[test]
    fn rgb_from_tuple() {
        let c: Rgb = (255, 128, 0).into();
        assert_eq!(c, Rgb { r: 255, g: 128, b: 0 });
    }

    #[test]
    fn rgb_from_hex_u32() {
        assert_eq!(Rgb::from(0x102030), Rgb { r: 16, g: 32, b: 48 });
        assert_eq!(Rgb::from(0xFF0000), Rgb { r: 255, g: 0, b: 0 });
        assert_eq!(Rgb::from(0x0000FF), Rgb { r: 0, g: 0, b: 255 });
    }
