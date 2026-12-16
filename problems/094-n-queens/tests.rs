    #[test]
    fn counts_small_boards() {
        assert_eq!(count_n_queens(4), 2);
        assert_eq!(count_n_queens(5), 10);
        assert_eq!(count_n_queens(6), 4);
    }

    #[test]
    fn no_solutions_for_two_and_three() {
        assert_eq!(count_n_queens(2), 0);
        assert_eq!(count_n_queens(3), 0);
    }

    #[test]
    fn counts_eight_queens() {
        assert_eq!(count_n_queens(8), 92);
    }

    #[test]
    fn first_solution_for_four() {
        assert_eq!(
            first_solution(4),
            Some(vec![".Q..".to_string(), "...Q".to_string(), "Q...".to_string(), "..Q.".to_string()])
        );
    }

    #[test]
    fn no_first_solution_for_two() {
        assert_eq!(first_solution(2), None);
    }

    #[test]
    fn eight_queens_board_is_valid() {
        let board = first_solution(8).unwrap();
        assert_eq!(board.len(), 8);
        let cols: Vec<usize> = board
            .iter()
            .map(|row| {
                assert_eq!(row.matches('Q').count(), 1);
                row.find('Q').unwrap()
            })
            .collect();
        for i in 0..8 {
            for j in (i + 1)..8 {
                assert_ne!(cols[i], cols[j]);
                assert_ne!((cols[i] as i32 - cols[j] as i32).abs(), (j - i) as i32);
            }
        }
    }
