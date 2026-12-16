    #[test]
    fn push_then_to_vec_is_lifo() {
        let mut l = List::new();
        l.push(1);
        l.push(2);
        l.push(3);
        assert_eq!(l.to_vec(), vec![3, 2, 1]);
        assert_eq!(l.len(), 3);
    }

    #[test]
    fn pop_returns_front_then_none() {
        let mut l = List::new();
        l.push(1);
        l.push(2);
        assert_eq!(l.pop(), Some(2));
        assert_eq!(l.pop(), Some(1));
        assert_eq!(l.pop(), None);
        assert!(l.is_empty());
    }

    #[test]
    fn reverse_flips_order() {
        let mut l = List::new();
        l.push(3);
        l.push(2);
        l.push(1);
        l.reverse();
        assert_eq!(l.to_vec(), vec![3, 2, 1]);
    }

    #[test]
    fn reverse_empty_and_single() {
        let mut empty = List::new();
        empty.reverse();
        assert!(empty.is_empty());
        let mut one = List::new();
        one.push(9);
        one.reverse();
        assert_eq!(one.to_vec(), vec![9]);
    }
