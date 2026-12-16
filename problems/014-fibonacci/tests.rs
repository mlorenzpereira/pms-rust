    #[test]
    fn base_cases() {
        assert_eq!(fib(0), 0);
        assert_eq!(fib(1), 1);
        assert_eq!(fib(2), 1);
    }

    #[test]
    fn small_values() {
        assert_eq!(fib(10), 55);
        assert_eq!(fib(20), 6765);
    }

    #[test]
    fn larger_values() {
        assert_eq!(fib(50), 12586269025);
        assert_eq!(fib(90), 2880067194370816120);
    }

    #[test]
    fn grows_monotonically() {
        for n in 3..20 {
            assert!(fib(n) > fib(n - 1));
        }
    }
