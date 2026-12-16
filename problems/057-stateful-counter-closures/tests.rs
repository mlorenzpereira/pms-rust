    #[test]
    fn counter_counts_up() {
        let mut c = make_counter();
        assert_eq!(c(), 1);
        assert_eq!(c(), 2);
        assert_eq!(c(), 3);
    }

    #[test]
    fn call_times_collects_results() {
        assert_eq!(call_times(make_counter(), 3), vec![1, 2, 3]);
    }

    #[test]
    fn zero_calls_gives_empty() {
        assert_eq!(call_times(make_counter(), 0), Vec::<u32>::new());
    }

    #[test]
    fn counters_are_independent() {
        let mut a = make_counter();
        let mut b = make_counter();
        a();
        a();
        assert_eq!(b(), 1);
        assert_eq!(a(), 3);
    }
