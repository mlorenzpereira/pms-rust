    #[test]
    fn add_then_stock() {
        let mut inv = Inventory::new();
        inv.add("apple", 5);
        inv.add("apple", 3);
        assert_eq!(inv.stock("apple"), Some(8));
    }

    #[test]
    fn unknown_item_has_no_stock() {
        let inv = Inventory::new();
        assert_eq!(inv.stock("pear"), None);
    }

    #[test]
    fn adding_zero_does_nothing() {
        let mut inv = Inventory::new();
        inv.add("pear", 0);
        assert_eq!(inv.stock("pear"), None);
    }

    #[test]
    fn remove_returns_remaining() {
        let mut inv = Inventory::new();
        inv.add("apple", 10);
        assert_eq!(inv.remove("apple", 4), Ok(6));
        assert_eq!(inv.stock("apple"), Some(6));
    }

    #[test]
    fn remove_errors() {
        let mut inv = Inventory::new();
        assert_eq!(
            inv.remove("ghost", 1),
            Err(InventoryError::NotFound("ghost".to_string()))
        );
        inv.add("apple", 2);
        assert_eq!(
            inv.remove("apple", 5),
            Err(InventoryError::InsufficientStock {
                item: "apple".to_string(),
                requested: 5,
                available: 2,
            })
        );
        assert_eq!(inv.stock("apple"), Some(2));
    }

    #[test]
    fn emptied_item_is_removed_and_totals_work() {
        let mut inv = Inventory::new();
        inv.add("apple", 3);
        inv.add("fig", 4);
        assert_eq!(inv.total_items(), 7);
        assert_eq!(inv.remove("apple", 3), Ok(0));
        assert_eq!(inv.stock("apple"), None);
        assert_eq!(inv.total_items(), 4);
    }
