    #[test]
    fn new_account_sets_owner_and_balance() {
        let a = new_account("ann", 100);
        assert_eq!(balance(&a), 100);
        assert_eq!(a.borrow().owner, "ann");
    }

    #[test]
    fn transfer_moves_money() {
        let a = new_account("ann", 100);
        let b = new_account("bob", 0);
        assert_eq!(transfer(&a, &b, 30), Ok(()));
        assert_eq!(balance(&a), 70);
        assert_eq!(balance(&b), 30);
    }

    #[test]
    fn insufficient_funds_leaves_balances_unchanged() {
        let a = new_account("ann", 10);
        let b = new_account("bob", 0);
        assert!(transfer(&a, &b, 30).is_err());
        assert_eq!(balance(&a), 10);
        assert_eq!(balance(&b), 0);
    }

    #[test]
    fn same_account_and_bad_amount_are_errors() {
        let a = new_account("ann", 50);
        let b = new_account("bob", 0);
        assert_eq!(
            transfer(&a, &a, 5),
            Err("cannot transfer to same account".to_string())
        );
        assert_eq!(
            transfer(&a, &b, 0),
            Err("amount must be positive".to_string())
        );
        assert_eq!(balance(&a), 50);
    }

    #[test]
    fn share_count_tracks_handles() {
        let a = new_account("ann", 1);
        assert_eq!(share_count(&a), 1);
        let b = Rc::clone(&a);
        assert_eq!(share_count(&a), 2);
        drop(b);
        assert_eq!(share_count(&a), 1);
    }

    #[test]
    fn clones_see_the_same_balance() {
        let a = new_account("ann", 0);
        let a2 = Rc::clone(&a);
        a2.borrow_mut().balance = 5;
        assert_eq!(balance(&a), 5);
    }
