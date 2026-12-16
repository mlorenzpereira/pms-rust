    #[test]
    fn example_from_description() {
        assert_eq!(round_robin(&[("A", 5), ("B", 2), ("C", 3)], 2), vec!["B", "C", "A"]);
    }

    #[test]
    fn no_jobs() {
        assert_eq!(round_robin(&[], 3), Vec::<String>::new());
    }

    #[test]
    fn large_quantum_finishes_in_input_order() {
        assert_eq!(round_robin(&[("x", 1), ("y", 3)], 10), vec!["x", "y"]);
    }

    #[test]
    fn quantum_one_interleaves() {
        assert_eq!(round_robin(&[("A", 2), ("B", 2)], 1), vec!["A", "B"]);
    }

    #[test]
    fn single_job() {
        assert_eq!(round_robin(&[("solo", 7)], 3), vec!["solo"]);
    }
