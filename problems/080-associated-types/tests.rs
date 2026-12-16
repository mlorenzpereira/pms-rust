    #[test]
    fn pair_get_and_len() {
        let p = Pair { a: 1, b: 2 };
        assert_eq!(p.len(), 2);
        assert_eq!(p.get(0), Some(&1));
        assert_eq!(p.get(1), Some(&2));
        assert_eq!(p.get(2), None);
    }

    #[test]
    fn last_item_uses_default_method() {
        let p = Pair { a: 1, b: 2 };
        assert_eq!(p.last_item(), Some(&2));
        let w = Words { items: vec!["a".to_string(), "b".to_string(), "c".to_string()] };
        assert_eq!(w.last_item(), Some(&"c".to_string()));
        let empty = Words { items: vec![] };
        assert_eq!(empty.last_item(), None);
    }

    #[test]
    fn sum_all_over_i32_container() {
        assert_eq!(sum_all(&Pair { a: 3, b: 4 }), 7);
        assert_eq!(sum_all(&Pair { a: i32::MAX, b: i32::MAX }), 2 * i32::MAX as i64);
    }

    #[test]
    fn first_or_falls_back_to_default() {
        let empty = Words { items: vec![] };
        assert_eq!(first_or(&empty, "none".to_string()), "none");
        let w = Words { items: vec!["x".to_string()] };
        assert_eq!(first_or(&w, "none".to_string()), "x");
    }

    #[test]
    fn count_matching_applies_predicate() {
        let w = Words {
            items: vec!["apple".to_string(), "kiwi".to_string(), "avocado".to_string()],
        };
        assert_eq!(count_matching(&w, |s: &String| s.starts_with('a')), 2);
        assert_eq!(count_matching(&w, |s: &String| s.is_empty()), 0);
    }
