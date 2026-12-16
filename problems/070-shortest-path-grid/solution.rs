use std::collections::VecDeque;

pub fn shortest_path(grid: &[Vec<char>], start: (usize, usize), end: (usize, usize)) -> Option<usize> {
    let open = |(r, c): (usize, usize)| r < grid.len() && c < grid[r].len() && grid[r][c] != '#';
    if !open(start) || !open(end) {
        return None;
    }
    if start == end {
        return Some(0);
    }

    let mut dist: Vec<Vec<Option<usize>>> = grid.iter().map(|row| vec![None; row.len()]).collect();
    let mut queue = VecDeque::new();
    dist[start.0][start.1] = Some(0);
    queue.push_back(start);

    let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if !open((nr, nc)) || dist[nr][nc].is_some() {
                continue;
            }
            dist[nr][nc] = Some(d + 1);
            if (nr, nc) == end {
                return Some(d + 1);
            }
            queue.push_back((nr, nc));
        }
    }
    None
}
