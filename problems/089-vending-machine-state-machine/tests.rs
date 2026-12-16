    #[test]
    fn full_purchase_flow() {
        let m = Machine::Idle.insert_coin(100).unwrap();
        assert_eq!(m, Machine::Collecting { credit: 100 });
        let m = m.insert_coin(25).unwrap();
        let m = m.select(Product::Soda).unwrap();
        assert_eq!(m, Machine::Dispensing { product: Product::Soda, change: 0 });
        let (m, out) = m.dispense();
        assert_eq!(m, Machine::Idle);
        assert_eq!(out, Some((Product::Soda, 0)));
    }

    #[test]
    fn returns_change() {
        let m = Machine::Idle
            .insert_coin(100)
            .unwrap()
            .insert_coin(100)
            .unwrap()
            .select(Product::Chips)
            .unwrap();
        assert_eq!(m, Machine::Dispensing { product: Product::Chips, change: 50 });
    }

    #[test]
    fn insufficient_credit_hands_machine_back() {
        let m = Machine::Idle.insert_coin(25).unwrap();
        let err = m.clone().select(Product::Chips).unwrap_err();
        assert_eq!(err, (Machine::Collecting { credit: 25 }, VendError::InsufficientCredit));
    }

    #[test]
    fn invalid_coin_is_rejected() {
        assert_eq!(
            Machine::Idle.insert_coin(3).unwrap_err(),
            (Machine::Idle, VendError::InvalidCoin)
        );
    }

    #[test]
    fn select_without_money_fails() {
        assert_eq!(
            Machine::Idle.select(Product::Candy).unwrap_err(),
            (Machine::Idle, VendError::NoMoney)
        );
    }

    #[test]
    fn refund_and_dispense_from_wrong_state_are_noops() {
        assert_eq!(Machine::Collecting { credit: 75 }.refund(), (Machine::Idle, 75));
        assert_eq!(Machine::Idle.refund(), (Machine::Idle, 0));
        let c = Machine::Collecting { credit: 10 };
        assert_eq!(c.clone().dispense(), (c, None));
    }
