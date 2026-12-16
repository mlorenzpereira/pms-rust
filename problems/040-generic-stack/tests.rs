    #[test]
    fn push_then_pop_is_lifo() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut s = Stack::new();
        assert_eq!(s.peek(), None);
        s.push("a".to_string());
        s.push("b".to_string());
        assert_eq!(s.peek(), Some(&"b".to_string()));
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn len_and_is_empty() {
        let mut s: Stack<u8> = Stack::new();
        assert!(s.is_empty());
        s.push(7);
        assert!(!s.is_empty());
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn works_with_owned_strings() {
        let mut s = Stack::new();
        s.push(String::from("first"));
        assert_eq!(s.pop().as_deref(), Some("first"));
    }
