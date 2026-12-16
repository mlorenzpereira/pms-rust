    #[test]
    fn small_values() {
        assert_eq!(factorial(0), Some(1));
        assert_eq!(factorial(1), Some(1));
        assert_eq!(factorial(5), Some(120));
    }

    #[test]
    fn largest_that_fits() {
        assert_eq!(factorial(20), Some(2432902008176640000));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(factorial(21), None);
        assert_eq!(factorial(100), None);
    }

    #[test]
    fn small_factorial_values() {
        assert_eq!(factorial(6), Some(720));
        assert_eq!(factorial(10), Some(3628800));
    }
