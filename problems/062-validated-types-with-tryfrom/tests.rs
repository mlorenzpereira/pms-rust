    #[test]
    fn even_numbers_accepted() {
        assert_eq!(EvenNumber::try_from(4).unwrap().value(), 4);
        assert_eq!(EvenNumber::try_from(-10).unwrap().value(), -10);
        assert_eq!(EvenNumber::try_from(0).unwrap().value(), 0);
    }

    #[test]
    fn odd_numbers_rejected() {
        assert_eq!(EvenNumber::try_from(7), Err(ValidationError::NotEven(7)));
        assert_eq!(EvenNumber::try_from(-3), Err(ValidationError::NotEven(-3)));
    }

    #[test]
    fn try_into_works_for_even() {
        let e: Result<EvenNumber, ValidationError> = 10_i64.try_into();
        assert_eq!(e.unwrap().value(), 10);
    }

    #[test]
    fn percentage_bounds() {
        assert_eq!(Percentage::try_from(0_i64).unwrap().value(), 0);
        assert_eq!(Percentage::try_from(100_i64).unwrap().value(), 100);
        assert_eq!(Percentage::try_from(50_i64).unwrap().value(), 50);
    }

    #[test]
    fn percentage_out_of_range() {
        assert_eq!(Percentage::try_from(101_i64), Err(ValidationError::OutOfRange(101)));
        assert_eq!(Percentage::try_from(-1_i64), Err(ValidationError::OutOfRange(-1)));
    }
