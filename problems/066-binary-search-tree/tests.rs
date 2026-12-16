    #[test]
    fn inorder_is_sorted() {
        let mut t = Bst::new();
        for v in [5, 3, 8, 1, 4] {
            assert!(t.insert(v));
        }
        assert_eq!(t.inorder(), vec![1, 3, 4, 5, 8]);
    }

    #[test]
    fn duplicate_insert_returns_false() {
        let mut t = Bst::new();
        assert!(t.insert(5));
        assert!(!t.insert(5));
        assert_eq!(t.inorder(), vec![5]);
    }

    #[test]
    fn contains_finds_present_values_only() {
        let mut t = Bst::new();
        for v in [5, 3, 8, 1, 4] {
            t.insert(v);
        }
        assert!(t.contains(4));
        assert!(t.contains(1));
        assert!(!t.contains(7));
        assert!(!Bst::new().contains(0));
    }

    #[test]
    fn height_of_balanced_and_skewed_trees() {
        let mut t = Bst::new();
        assert_eq!(t.height(), 0);
        for v in [5, 3, 8, 1, 4] {
            t.insert(v);
        }
        assert_eq!(t.height(), 3);
        let mut skew = Bst::new();
        for v in 1..=5 {
            skew.insert(v);
        }
        assert_eq!(skew.height(), 5);
    }
