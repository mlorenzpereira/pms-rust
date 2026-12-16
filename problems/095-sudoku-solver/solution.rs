fn can_place(board: &[[u8; 9]; 9], r: usize, c: usize, v: u8) -> bool {
    for i in 0..9 {
        if board[r][i] == v || board[i][c] == v {
            return false;
        }
    }
    let (br, bc) = (r / 3 * 3, c / 3 * 3);
    for i in 0..3 {
        for j in 0..3 {
            if board[br + i][bc + j] == v {
                return false;
            }
        }
    }
    true
}

fn search(board: &mut [[u8; 9]; 9]) -> bool {
    for r in 0..9 {
        for c in 0..9 {
            if board[r][c] == 0 {
                for v in 1..=9u8 {
                    if can_place(board, r, c, v) {
                        board[r][c] = v;
                        if search(board) {
                            return true;
                        }
                        board[r][c] = 0;
                    }
                }
                return false;
            }
        }
    }
    true
}

pub fn solve(board: &mut [[u8; 9]; 9]) -> bool {
    for r in 0..9 {
        for c in 0..9 {
            let v = board[r][c];
            if v == 0 {
                continue;
            }
            if v > 9 {
                return false;
            }
            board[r][c] = 0;
            let ok = can_place(board, r, c, v);
            board[r][c] = v;
            if !ok {
                return false;
            }
        }
    }
    search(board)
}
