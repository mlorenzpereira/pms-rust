    #[test]
    fn sums_large_slice_across_workers() {
        let nums: Vec<u64> = (1..=10_000).collect();
        assert_eq!(parallel_sum(&nums, 4), 50_005_000);
    }

    #[test]
    fn zero_workers_behaves_like_one() {
        let nums: Vec<u64> = (1..=10).collect();
        assert_eq!(parallel_sum(&nums, 0), 55);
    }

    #[test]
    fn empty_slice_is_zero() {
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn more_workers_than_elements() {
        assert_eq!(parallel_sum(&[1, 2, 3], 10), 6);
    }

    #[test]
    fn result_matches_sequential_sum() {
        let nums: Vec<u64> = (0..997).map(|i| i * i).collect();
        let expected: u64 = nums.iter().sum();
        for w in 1..=8 {
            assert_eq!(parallel_sum(&nums, w), expected);
        }
    }
