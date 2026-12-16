    #[test]
    fn classic_example() {
        assert_eq!(knapsack(&[(1, 1), (3, 4), (4, 5), (5, 7)], 7), 9);
    }

    #[test]
    fn exact_fit_example() {
        assert_eq!(knapsack(&[(2, 3), (3, 4), (4, 5), (5, 6)], 5), 7);
    }

    #[test]
    fn zero_capacity_or_no_items() {
        assert_eq!(knapsack(&[(1, 10)], 0), 0);
        assert_eq!(knapsack(&[], 10), 0);
    }

    #[test]
    fn oversized_item_is_ignored() {
        assert_eq!(knapsack(&[(10, 100)], 5), 0);
    }

    #[test]
    fn each_item_used_at_most_once() {
        assert_eq!(knapsack(&[(1, 1), (1, 2)], 1), 2);
        assert_eq!(knapsack(&[(1, 5)], 3), 5);
    }
