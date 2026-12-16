    #[test]
    fn single_values() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn list_of_five() {
        let v = fizzbuzz_list(5);
        assert_eq!(v, vec!["1", "2", "Fizz", "4", "Buzz"]);
    }

    #[test]
    fn list_of_fifteen_ends_with_fizzbuzz() {
        let v = fizzbuzz_list(15);
        assert_eq!(v.len(), 15);
        assert_eq!(v[14], "FizzBuzz");
        assert_eq!(v[9], "Buzz");
    }

    #[test]
    fn empty_list_for_zero() {
        assert!(fizzbuzz_list(0).is_empty());
    }
