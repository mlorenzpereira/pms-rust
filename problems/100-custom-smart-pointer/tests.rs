    #[test]
    fn deref_reads_inner_value() {
        let b = MyBox::new(5);
        assert_eq!(*b + 1, 6);
    }

    #[test]
    fn deref_mut_allows_method_calls() {
        let mut b = MyBox::new(vec![1]);
        b.push(2);
        assert_eq!(b.len(), 2);
        *b = vec![9];
        assert_eq!(*b, vec![9]);
    }

    #[test]
    fn deref_coercion_to_str() {
        assert_eq!(greet(&MyBox::new(String::from("Rust"))), "Hello, Rust!");
    }

    #[test]
    fn into_inner_returns_value() {
        assert_eq!(MyBox::new(String::from("x")).into_inner(), "x");
    }

    #[test]
    fn guards_drop_in_reverse_order_and_count() {
        let drops = Rc::new(Cell::new(0));
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        {
            let _a = Guard::new("a", Rc::clone(&drops), Rc::clone(&log));
            let _b = Guard::new("b", Rc::clone(&drops), Rc::clone(&log));
            assert_eq!(drops.get(), 0);
        }
        assert_eq!(drops.get(), 2);
        assert_eq!(*log.borrow(), vec!["dropped b".to_string(), "dropped a".to_string()]);
    }

    #[test]
    fn underscore_binding_drops_immediately() {
        let drops = Rc::new(Cell::new(0));
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let _ = Guard::new("temp", Rc::clone(&drops), Rc::clone(&log));
        assert_eq!(drops.get(), 1);
        assert_eq!(log.borrow().len(), 1);
    }
