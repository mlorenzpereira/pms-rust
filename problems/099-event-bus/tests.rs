    use std::cell::RefCell;
    use std::rc::Rc;

    fn ev(topic: &str, payload: &str) -> Event {
        Event { topic: topic.to_string(), payload: payload.to_string() }
    }

    #[test]
    fn delivers_events_to_matching_subscribers() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = EventBus::new();
        let l1 = Rc::clone(&log);
        bus.subscribe("user", move |e: &Event| l1.borrow_mut().push(format!("a:{}", e.payload)));
        let l2 = Rc::clone(&log);
        bus.subscribe("user", move |e: &Event| l2.borrow_mut().push(format!("b:{}", e.payload)));

        assert_eq!(bus.emit(&ev("user", "login")), 2);
        assert_eq!(*log.borrow(), vec!["a:login".to_string(), "b:login".to_string()]);
    }

    #[test]
    fn other_topics_are_not_called() {
        let hits = Rc::new(RefCell::new(0));
        let mut bus = EventBus::new();
        let h = Rc::clone(&hits);
        bus.subscribe("user", move |_e: &Event| *h.borrow_mut() += 1);
        assert_eq!(bus.emit(&ev("order", "x")), 0);
        assert_eq!(*hits.borrow(), 0);
    }

    #[test]
    fn unsubscribe_removes_handler() {
        let hits = Rc::new(RefCell::new(0));
        let mut bus = EventBus::new();
        let h = Rc::clone(&hits);
        let id = bus.subscribe("t", move |_e: &Event| *h.borrow_mut() += 1);
        assert_eq!(bus.subscriber_count("t"), 1);
        assert!(bus.unsubscribe(id));
        assert!(!bus.unsubscribe(id));
        assert_eq!(bus.subscriber_count("t"), 0);
        assert_eq!(bus.emit(&ev("t", "p")), 0);
        assert_eq!(*hits.borrow(), 0);
    }

    #[test]
    fn subscription_ids_are_unique() {
        let mut bus = EventBus::new();
        let a = bus.subscribe("t", |_e: &Event| {});
        let b = bus.subscribe("t", |_e: &Event| {});
        let c = bus.subscribe("u", |_e: &Event| {});
        assert!(a != b && b != c && a != c);
        assert_eq!(bus.subscriber_count("u"), 1);
    }
