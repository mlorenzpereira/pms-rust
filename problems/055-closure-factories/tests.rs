    #[test]
    fn adder_adds() {
        let add3 = make_adder(3);
        assert_eq!(add3(4), 7);
    }

    #[test]
    fn multiplier_multiplies() {
        assert_eq!(make_multiplier(3)(4), 12);
    }

    #[test]
    fn compose_runs_right_side_first() {
        let f = compose(|x| x + 1, |x| x * 2);
        assert_eq!(f(5), 11);
    }

    #[test]
    fn closures_hold_independent_state() {
        let a = make_adder(1);
        let b = make_adder(100);
        assert_eq!((a(0), b(0)), (1, 100));
    }
