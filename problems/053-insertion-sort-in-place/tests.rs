    #[test]
    fn sorts_integers() {
        let mut v = [5, 2, 9, 1, 5, 6];
        insertion_sort(&mut v);
        assert_eq!(v, [1, 2, 5, 5, 6, 9]);
    }

    #[test]
    fn sorts_strings() {
        let mut v = vec!["pear", "apple", "fig"];
        insertion_sort(&mut v);
        assert_eq!(v, vec!["apple", "fig", "pear"]);
    }

    #[test]
    fn handles_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        insertion_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = [42];
        insertion_sort(&mut one);
        assert_eq!(one, [42]);
    }

    #[test]
    fn already_sorted_and_reversed() {
        let mut a = [1, 2, 3, 4];
        insertion_sort(&mut a);
        assert_eq!(a, [1, 2, 3, 4]);
        let mut b = [4, 3, 2, 1];
        insertion_sort(&mut b);
        assert_eq!(b, [1, 2, 3, 4]);
    }
