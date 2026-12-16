    #[test]
    fn squares_small_input() {
        assert_eq!(squares_via_channel(&[1, 2, 3], 2), vec![1, 4, 9]);
    }

    #[test]
    fn negatives_and_more_workers_than_items() {
        assert_eq!(squares_via_channel(&[-3, 2], 5), vec![4, 9]);
    }

    #[test]
    fn empty_input() {
        assert_eq!(squares_via_channel(&[], 3), Vec::<i64>::new());
    }

    #[test]
    fn zero_workers_is_treated_as_one() {
        assert_eq!(squares_via_channel(&[4, 5], 0), vec![16, 25]);
    }

    #[test]
    fn many_items_across_seven_workers() {
        let nums: Vec<i64> = (1..=100).collect();
        let out = squares_via_channel(&nums, 7);
        assert_eq!(out.len(), 100);
        assert_eq!(out.iter().sum::<i64>(), 338350);
        assert!(out.windows(2).all(|w| w[0] <= w[1]));
    }
