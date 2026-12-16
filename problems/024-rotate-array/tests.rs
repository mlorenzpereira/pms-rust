    #[test]
    fn rotates_left_by_k() {
        assert_eq!(rotate([1, 2, 3, 4, 5], 2), [3, 4, 5, 1, 2]);
    }

    #[test]
    fn zero_rotation_is_identity() {
        assert_eq!(rotate([1, 2, 3], 0), [1, 2, 3]);
    }

    #[test]
    fn k_larger_than_length_wraps() {
        assert_eq!(rotate([1, 2, 3], 4), [2, 3, 1]);
    }

    #[test]
    fn single_element_and_empty() {
        assert_eq!(rotate([9], 5), [9]);
        let empty: [i32; 0] = rotate([], 3);
        assert_eq!(empty, []);
    }
