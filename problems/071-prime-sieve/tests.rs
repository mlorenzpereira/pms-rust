    #[test]
    fn small_limits_are_empty_below_two() {
        assert_eq!(primes_up_to(0), Vec::<usize>::new());
        assert_eq!(primes_up_to(1), Vec::<usize>::new());
    }

    #[test]
    fn two_is_the_first_prime() {
        assert_eq!(primes_up_to(2), vec![2]);
    }

    #[test]
    fn primes_up_to_thirty() {
        assert_eq!(primes_up_to(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn limit_is_inclusive() {
        assert_eq!(primes_up_to(10), vec![2, 3, 5, 7]);
    }

    #[test]
    fn counts_primes_below_one_hundred() {
        let primes = primes_up_to(100);
        assert_eq!(primes.len(), 25);
        assert_eq!(primes.last(), Some(&97));
    }
