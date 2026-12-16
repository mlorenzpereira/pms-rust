    #[test]
    fn deposit_increases_balance() {
        let mut a = Account::new(1);
        assert_eq!(a.deposit(500), Ok(()));
        assert_eq!(a.balance(), 500);
    }

    #[test]
    fn withdraw_decreases_balance() {
        let mut a = Account::new(1);
        a.deposit(100).unwrap();
        assert_eq!(a.withdraw(30), Ok(()));
        assert_eq!(a.balance(), 70);
    }

    #[test]
    fn overdraw_is_rejected_and_balance_kept() {
        let mut a = Account::new(1);
        a.deposit(30).unwrap();
        assert_eq!(
            a.withdraw(50),
            Err(BankError::InsufficientFunds { requested: 50, available: 30 })
        );
        assert_eq!(a.balance(), 30);
    }

    #[test]
    fn zero_amounts_are_invalid() {
        let mut a = Account::new(1);
        assert_eq!(a.deposit(0), Err(BankError::InvalidAmount));
        assert_eq!(a.withdraw(0), Err(BankError::InvalidAmount));
    }

    #[test]
    fn transfer_moves_money() {
        let mut a = Account::new(1);
        let mut b = Account::new(2);
        a.deposit(100).unwrap();
        assert_eq!(transfer(&mut a, &mut b, 40), Ok(()));
        assert_eq!(a.balance(), 60);
        assert_eq!(b.balance(), 40);
    }

    #[test]
    fn failed_transfer_changes_nothing() {
        let mut a = Account::new(1);
        let mut b = Account::new(2);
        a.deposit(10).unwrap();
        assert!(transfer(&mut a, &mut b, 25).is_err());
        assert_eq!(a.balance(), 10);
        assert_eq!(b.balance(), 0);
    }
