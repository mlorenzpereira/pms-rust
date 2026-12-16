    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn single_island() {
        let mut g = grid(&["11110", "11010", "11000", "00000"]);
        assert_eq!(num_islands(&mut g), 1);
    }

    #[test]
    fn three_islands() {
        let mut g = grid(&["11000", "11000", "00100", "00011"]);
        assert_eq!(num_islands(&mut g), 3);
    }

    #[test]
    fn diagonal_is_not_connected() {
        let mut g = grid(&["10", "01"]);
        assert_eq!(num_islands(&mut g), 2);
    }

    #[test]
    fn all_water_and_empty() {
        let mut w = grid(&["000", "000"]);
        assert_eq!(num_islands(&mut w), 0);
        let mut e: Vec<Vec<char>> = vec![];
        assert_eq!(num_islands(&mut e), 0);
    }

    #[test]
    fn large_land_mass_does_not_overflow_stack() {
        let mut g = vec![vec!['1'; 300]; 300];
        assert_eq!(num_islands(&mut g), 1);
    }
