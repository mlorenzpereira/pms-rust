    #[test]
    fn top_grades() {
        assert_eq!(grade(100), 'A');
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
    }

    #[test]
    fn middle_grades() {
        assert_eq!(grade(80), 'B');
        assert_eq!(grade(70), 'C');
        assert_eq!(grade(69), 'D');
    }

    #[test]
    fn failing_grades() {
        assert_eq!(grade(60), 'D');
        assert_eq!(grade(59), 'F');
        assert_eq!(grade(0), 'F');
    }

    #[test]
    fn boundary_values() {
        assert_eq!(grade(79), 'C');
        assert_eq!(grade(80), 'B');
        assert_eq!(grade(1000), 'A');
    }
