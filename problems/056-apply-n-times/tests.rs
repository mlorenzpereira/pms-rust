    #[test]
    fn doubles_three_times() {
        assert_eq!(apply_n(|x| x * 2, 3, 1), 8);
    }

    #[test]
    fn zero_times_returns_input() {
        assert_eq!(apply_n(|x| x + 1, 0, 5), 5);
    }

    #[test]
    fn works_with_owned_strings() {
        assert_eq!(apply_n(|s: String| s + "!", 2, "hi".to_string()), "hi!!");
    }

    #[test]
    fn squares_twice() {
        assert_eq!(apply_n(|x| x * x, 2, 2), 16);
    }
