    #[test]
    fn leap_year_rules() {
        assert!(is_leap(2024));
        assert!(!is_leap(2023));
    }

    #[test]
    fn century_years() {
        assert!(!is_leap(1900));
        assert!(is_leap(2000));
    }

    #[test]
    fn february_length() {
        assert_eq!(days_in_month(2024, 2), Some(29));
        assert_eq!(days_in_month(2023, 2), Some(28));
    }

    #[test]
    fn other_month_lengths() {
        assert_eq!(days_in_month(2023, 4), Some(30));
        assert_eq!(days_in_month(2023, 12), Some(31));
    }

    #[test]
    fn invalid_month_is_none() {
        assert_eq!(days_in_month(2023, 0), None);
        assert_eq!(days_in_month(2023, 13), None);
    }
