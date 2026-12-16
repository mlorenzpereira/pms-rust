    #[test]
    fn precedence_and_parentheses() {
        assert_eq!(eval("2*(3+4)"), Ok(14));
        assert_eq!(eval("1+2*3"), Ok(7));
    }

    #[test]
    fn subtraction_and_division_are_left_associative() {
        assert_eq!(eval("10 - 2 - 3"), Ok(5));
        assert_eq!(eval("8/3"), Ok(2));
        assert_eq!(eval("100 / 10 / 5"), Ok(2));
    }

    #[test]
    fn unary_minus_and_whitespace() {
        assert_eq!(eval("-(4-6)*3"), Ok(6));
        assert_eq!(eval("2*-3"), Ok(-6));
        assert_eq!(eval("  42\t"), Ok(42));
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_eq!(eval("7/0"), Err("division by zero".to_string()));
    }

    #[test]
    fn malformed_input_is_an_error() {
        assert!(eval("2+").is_err());
        assert!(eval("(1").is_err());
        assert!(eval("1)").is_err());
        assert!(eval("2 $ 3").is_err());
        assert!(eval("").is_err());
    }

    #[test]
    fn oversized_number_is_an_error() {
        assert!(eval("99999999999999999999999").is_err());
    }
