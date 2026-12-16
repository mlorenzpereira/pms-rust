    const PUZZLE: [[u8; 9]; 9] = [
        [5, 3, 0, 0, 7, 0, 0, 0, 0],
        [6, 0, 0, 1, 9, 5, 0, 0, 0],
        [0, 9, 8, 0, 0, 0, 0, 6, 0],
        [8, 0, 0, 0, 6, 0, 0, 0, 3],
        [4, 0, 0, 8, 0, 3, 0, 0, 1],
        [7, 0, 0, 0, 2, 0, 0, 0, 6],
        [0, 6, 0, 0, 0, 0, 2, 8, 0],
        [0, 0, 0, 4, 1, 9, 0, 0, 5],
        [0, 0, 0, 0, 8, 0, 0, 7, 9],
    ];

    const SOLUTION: [[u8; 9]; 9] = [
        [5, 3, 4, 6, 7, 8, 9, 1, 2],
        [6, 7, 2, 1, 9, 5, 3, 4, 8],
        [1, 9, 8, 3, 4, 2, 5, 6, 7],
        [8, 5, 9, 7, 6, 1, 4, 2, 3],
        [4, 2, 6, 8, 5, 3, 7, 9, 1],
        [7, 1, 3, 9, 2, 4, 8, 5, 6],
        [9, 6, 1, 5, 3, 7, 2, 8, 4],
        [2, 8, 7, 4, 1, 9, 6, 3, 5],
        [3, 4, 5, 2, 8, 6, 1, 7, 9],
    ];

    fn is_valid_solution(b: &[[u8; 9]; 9]) -> bool {
        for i in 0..9 {
            let mut row = [false; 10];
            let mut col = [false; 10];
            let mut bx = [false; 10];
            for j in 0..9 {
                let (r, c) = (b[i][j] as usize, b[j][i] as usize);
                if r == 0 || row[r] || c == 0 || col[c] {
                    return false;
                }
                row[r] = true;
                col[c] = true;
                let (br, bc) = (i / 3 * 3 + j / 3, i % 3 * 3 + j % 3);
                let v = b[br][bc] as usize;
                if v == 0 || bx[v] {
                    return false;
                }
                bx[v] = true;
            }
        }
        true
    }

    #[test]
    fn solves_classic_puzzle() {
        let mut board = PUZZLE;
        assert!(solve(&mut board));
        assert_eq!(board, SOLUTION);
    }

    #[test]
    fn keeps_given_clues() {
        let mut board = PUZZLE;
        assert!(solve(&mut board));
        for r in 0..9 {
            for c in 0..9 {
                if PUZZLE[r][c] != 0 {
                    assert_eq!(board[r][c], PUZZLE[r][c]);
                }
            }
        }
    }

    #[test]
    fn solves_empty_board_to_a_valid_grid() {
        let mut board = [[0u8; 9]; 9];
        assert!(solve(&mut board));
        assert!(is_valid_solution(&board));
    }

    #[test]
    fn conflicting_clues_are_unsolvable() {
        let mut board = PUZZLE;
        board[0][2] = 5; // second 5 in row 0
        assert!(!solve(&mut board));
    }

    #[test]
    fn already_solved_board_returns_true() {
        let mut board = SOLUTION;
        assert!(solve(&mut board));
        assert_eq!(board, SOLUTION);
    }
