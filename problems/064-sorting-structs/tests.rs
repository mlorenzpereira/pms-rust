    fn emp(dept: &str, name: &str, age: u32, salary: u32) -> Employee {
        Employee { dept: dept.to_string(), name: name.to_string(), age, salary }
    }

    fn names(v: &[Employee]) -> Vec<&str> {
        v.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn natural_sort_is_dept_then_name() {
        let mut v = vec![
            emp("Sales", "Zed", 30, 10),
            emp("Eng", "Bob", 40, 20),
            emp("Eng", "Alice", 25, 30),
            emp("Sales", "Amy", 50, 5),
        ];
        sort_natural(&mut v);
        assert_eq!(names(&v), vec!["Alice", "Bob", "Amy", "Zed"]);
    }

    #[test]
    fn pay_desc_breaks_ties_by_name() {
        let mut v = vec![
            emp("Eng", "Zed", 30, 10),
            emp("Eng", "Bob", 40, 30),
            emp("Eng", "Alice", 25, 30),
            emp("Eng", "Amy", 50, 5),
        ];
        sort_by_pay_desc(&mut v);
        assert_eq!(names(&v), vec!["Alice", "Bob", "Zed", "Amy"]);
    }

    #[test]
    fn youngest_first_is_stable() {
        let mut v = vec![
            emp("Eng", "Zed", 30, 10),
            emp("Eng", "Bob", 40, 20),
            emp("Eng", "Alice", 25, 30),
            emp("Eng", "Amy", 30, 5),
        ];
        sort_youngest_first(&mut v);
        assert_eq!(names(&v), vec!["Alice", "Zed", "Amy", "Bob"]);
    }

    #[test]
    fn natural_sort_handles_single_element() {
        let mut v = vec![emp("Eng", "Solo", 1, 1)];
        sort_natural(&mut v);
        assert_eq!(names(&v), vec!["Solo"]);
    }
