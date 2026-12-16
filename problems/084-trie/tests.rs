    #[test]
    fn search_requires_complete_word() {
        let mut t = Trie::new();
        t.insert("apple");
        assert!(t.search("apple"));
        assert!(!t.search("appl"));
        assert!(!t.search("apples"));
    }

    #[test]
    fn starts_with_checks_prefixes() {
        let mut t = Trie::new();
        t.insert("apple");
        assert!(t.starts_with("ap"));
        assert!(t.starts_with(""));
        assert!(!t.starts_with("b"));
    }

    #[test]
    fn words_with_prefix_are_sorted() {
        let mut t = Trie::new();
        for w in ["apple", "app", "banana"] {
            t.insert(w);
        }
        assert_eq!(t.words_with_prefix("ap"), vec!["app", "apple"]);
        assert_eq!(
            t.words_with_prefix(""),
            vec!["app", "apple", "banana"]
        );
        assert_eq!(t.words_with_prefix("z"), Vec::<String>::new());
    }

    #[test]
    fn duplicate_insert_is_harmless() {
        let mut t = Trie::new();
        t.insert("app");
        t.insert("app");
        assert_eq!(t.words_with_prefix("app"), vec!["app"]);
    }

    #[test]
    fn empty_word_and_unicode() {
        let mut t = Trie::new();
        t.insert("");
        t.insert("café");
        assert!(t.search(""));
        assert!(t.search("café"));
        assert!(!t.search("cafe"));
    }

    #[test]
    fn prefix_word_is_found_under_longer_word() {
        let mut t = Trie::new();
        t.insert("car");
        t.insert("cart");
        assert!(t.search("car"));
        assert_eq!(t.words_with_prefix("car"), vec!["car", "cart"]);
    }
