    #[test]
    fn finds_maximum() {
        assert_eq!(largest(&[3, 9, 2]), Some(9));
    }

    #[test]
    fn all_negative() {
        assert_eq!(largest(&[-5, -1, -8]), Some(-1));
    }

    #[test]
    fn single_and_empty() {
        assert_eq!(largest(&[4]), Some(4));
        assert_eq!(largest(&[]), None);
    }

    #[test]
    fn handles_duplicates() {
        assert_eq!(largest(&[5, 5, 5]), Some(5));
    }
