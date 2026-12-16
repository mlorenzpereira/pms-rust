    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_input_is_none() {
        assert_eq!(stats(&[]), None);
    }

    #[test]
    fn computes_min_max_mean() {
        let (min, max, mean) = stats(&[20.5, 18.0, 25.0, 22.5]).unwrap();
        assert!(close(min, 18.0));
        assert!(close(max, 25.0));
        assert!(close(mean, 21.5));
    }

    #[test]
    fn single_value() {
        let (min, max, mean) = stats(&[7.0]).unwrap();
        assert!(close(min, 7.0) && close(max, 7.0) && close(mean, 7.0));
    }

    #[test]
    fn negative_values() {
        let (min, max, mean) = stats(&[-5.0, -1.5]).unwrap();
        assert!(close(min, -5.0));
        assert!(close(max, -1.5));
        assert!(close(mean, -3.25));
    }
