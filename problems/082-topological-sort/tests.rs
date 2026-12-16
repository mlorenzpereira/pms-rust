    #[test]
    fn simple_chain_is_ordered() {
        assert_eq!(
            topo_sort(&[("a", "b"), ("b", "c")]).unwrap(),
            vec!["a", "b", "c"]
        );
    }

    #[test]
    fn ties_are_broken_alphabetically() {
        assert_eq!(
            topo_sort(&[("c", "d"), ("a", "b")]).unwrap(),
            vec!["a", "b", "c", "d"]
        );
    }

    #[test]
    fn dependencies_before_dependents() {
        let order = topo_sort(&[
            ("wake", "shower"),
            ("shower", "dress"),
            ("dress", "shoes"),
            ("socks", "shoes"),
        ])
        .unwrap();
        assert_eq!(order, vec!["socks", "wake", "shower", "dress", "shoes"]);
    }

    #[test]
    fn cycle_is_an_error() {
        assert_eq!(
            topo_sort(&[("a", "b"), ("b", "c"), ("c", "a")]),
            Err("cycle detected".to_string())
        );
    }

    #[test]
    fn self_loop_is_a_cycle() {
        assert!(topo_sort(&[("a", "a")]).is_err());
    }

    #[test]
    fn empty_input_gives_empty_order() {
        assert_eq!(topo_sort(&[]), Ok(Vec::<String>::new()));
    }
