    #[test]
    fn sorts_and_removes_duplicates() {
        assert_eq!(unique_sorted(vec![3, 1, 2, 3, 1]), vec![1, 2, 3]);
    }

    #[test]
    fn empty_input() {
        assert_eq!(unique_sorted(vec![]), Vec::<i32>::new());
    }

    #[test]
    fn removes_negatives_keeping_order() {
        let mut v = vec![1, -2, 0, -3, 4];
        remove_negatives(&mut v);
        assert_eq!(v, vec![1, 0, 4]);
    }

    #[test]
    fn all_negative_becomes_empty() {
        let mut v = vec![-1, -5];
        remove_negatives(&mut v);
        assert!(v.is_empty());
    }
