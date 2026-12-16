pub fn num_islands(grid: &mut Vec<Vec<char>>) -> usize {
    let rows = grid.len();
    let mut count = 0;
    for r in 0..rows {
        for c in 0..grid[r].len() {
            if grid[r][c] != '1' {
                continue;
            }
            count += 1;
            grid[r][c] = '0';
            let mut stack = vec![(r, c)];
            while let Some((y, x)) = stack.pop() {
                let mut next = Vec::with_capacity(4);
                if y > 0 {
                    next.push((y - 1, x));
                }
                if x > 0 {
                    next.push((y, x - 1));
                }
                if y + 1 < rows {
                    next.push((y + 1, x));
                }
                if x + 1 < grid[y].len() {
                    next.push((y, x + 1));
                }
                for (ny, nx) in next {
                    if grid[ny][nx] == '1' {
                        grid[ny][nx] = '0';
                        stack.push((ny, nx));
                    }
                }
            }
        }
    }
    count
}
