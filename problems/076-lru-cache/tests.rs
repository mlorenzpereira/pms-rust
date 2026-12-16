    #[test]
    fn get_returns_stored_value() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        assert_eq!(c.get(1), Some(10));
        assert_eq!(c.get(9), None);
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        c.put(3, 3);
        assert_eq!(c.get(1), None);
        assert_eq!(c.get(2), Some(2));
        assert_eq!(c.get(3), Some(3));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn get_refreshes_recency() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), Some(1));
        c.put(3, 3);
        assert_eq!(c.get(2), None);
        assert_eq!(c.get(1), Some(1));
    }

    #[test]
    fn updating_existing_key_does_not_evict() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        c.put(1, 100);
        assert_eq!(c.len(), 2);
        assert_eq!(c.get(1), Some(100));
        assert_eq!(c.get(2), Some(2));
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut c = LruCache::new(0);
        c.put(1, 1);
        assert_eq!(c.get(1), None);
        assert!(c.is_empty());
    }
