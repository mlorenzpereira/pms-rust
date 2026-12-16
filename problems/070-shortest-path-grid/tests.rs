    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn open_grid_distance() {
        let g = grid(&["...", "...", "..."]);
        assert_eq!(shortest_path(&g, (0, 0), (2, 2)), Some(4));
    }

    #[test]
    fn walls_force_detour() {
        let g = grid(&["..#.", ".##.", "...."]);
        assert_eq!(shortest_path(&g, (0, 0), (0, 3)), Some(7));
    }

    #[test]
    fn no_path_returns_none() {
        let g = grid(&[".#.", "##.", "..."]);
        assert_eq!(shortest_path(&g, (0, 0), (0, 2)), None);
    }

    #[test]
    fn wall_or_out_of_bounds_endpoints_return_none() {
        let g = grid(&["#.", ".."]);
        assert_eq!(shortest_path(&g, (0, 0), (1, 1)), None);
        assert_eq!(shortest_path(&g, (1, 1), (5, 5)), None);
        assert_eq!(shortest_path(&[], (0, 0), (0, 0)), None);
    }

    #[test]
    fn same_start_and_end_is_zero() {
        let g = grid(&["..", ".."]);
        assert_eq!(shortest_path(&g, (1, 0), (1, 0)), Some(0));
    }
