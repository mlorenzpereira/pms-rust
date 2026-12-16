    #[test]
    fn examples() {
        assert_eq!(int_to_roman(1994), Some("MCMXCIV".to_string()));
        assert_eq!(int_to_roman(58), Some("LVIII".to_string()));
    }

    #[test]
    fn subtractive_forms() {
        assert_eq!(int_to_roman(4), Some("IV".to_string()));
        assert_eq!(int_to_roman(9), Some("IX".to_string()));
        assert_eq!(int_to_roman(1), Some("I".to_string()));
    }

    #[test]
    fn upper_bound() {
        assert_eq!(int_to_roman(3999), Some("MMMCMXCIX".to_string()));
    }

    #[test]
    fn out_of_range_is_none() {
        assert_eq!(int_to_roman(0), None);
        assert_eq!(int_to_roman(4000), None);
    }
