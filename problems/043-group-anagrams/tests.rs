    #[test]
    fn classic_example() {
        assert_eq!(
            group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]),
            vec![
                vec!["ate", "eat", "tea"],
                vec!["bat"],
                vec!["nat", "tan"],
            ]
        );
    }

    #[test]
    fn no_anagrams_gives_singletons() {
        assert_eq!(group_anagrams(&["abc", "xyz"]), vec![vec!["abc"], vec!["xyz"]]);
    }

    #[test]
    fn empty_input() {
        assert_eq!(group_anagrams(&[]), Vec::<Vec<String>>::new());
    }

    #[test]
    fn single_word() {
        assert_eq!(group_anagrams(&["solo"]), vec![vec!["solo"]]);
    }
