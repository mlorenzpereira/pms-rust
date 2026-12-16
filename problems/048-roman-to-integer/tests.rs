    #[test]
    fn additive() {
        assert_eq!(roman_to_int("III"), Some(3));
        assert_eq!(roman_to_int("LVIII"), Some(58));
    }

    #[test]
    fn subtractive_pairs() {
        assert_eq!(roman_to_int("IV"), Some(4));
        assert_eq!(roman_to_int("IX"), Some(9));
    }

    #[test]
    fn long_example() {
        assert_eq!(roman_to_int("MCMXCIV"), Some(1994));
        assert_eq!(roman_to_int("MMMCMXCIX"), Some(3999));
    }

    #[test]
    fn invalid_characters() {
        assert_eq!(roman_to_int("ABC"), None);
        assert_eq!(roman_to_int("xiv"), None);
    }
