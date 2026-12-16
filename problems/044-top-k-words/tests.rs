    #[test]
    fn counts_and_ranks() {
        assert_eq!(
            top_k("the cat the dog the cat", 2),
            vec![("the".to_string(), 3), ("cat".to_string(), 2)]
        );
    }

    #[test]
    fn ties_break_alphabetically() {
        assert_eq!(
            top_k("b a b a c", 3),
            vec![("a".to_string(), 2), ("b".to_string(), 2), ("c".to_string(), 1)]
        );
    }

    #[test]
    fn case_and_punctuation_are_normalised() {
        let r = top_k("The cat, the DOG. the?", 1);
        assert_eq!(r, vec![("the".to_string(), 3)]);
    }

    #[test]
    fn k_zero_and_k_too_large() {
        assert_eq!(top_k("a b", 0), Vec::<(String, usize)>::new());
        assert_eq!(top_k("a b", 10).len(), 2);
    }
