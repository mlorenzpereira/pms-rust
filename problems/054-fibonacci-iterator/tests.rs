    #[test]
    fn first_ten_values() {
        let v: Vec<u64> = Fib::new().take(10).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn skip_adaptor() {
        assert_eq!(Fib::new().skip(10).next(), Some(55));
    }

    #[test]
    fn sum_of_first_ten() {
        assert_eq!(Fib::new().take(10).sum::<u64>(), 88);
    }

    #[test]
    fn ends_at_last_u64_fibonacci() {
        let all: Vec<u64> = Fib::new().collect();
        assert_eq!(all.len(), 94);
        assert_eq!(*all.last().unwrap(), 12200160415121876738);
    }
