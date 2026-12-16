struct Board {
    n: usize,
    cols: Vec<bool>,
    diag1: Vec<bool>,
    diag2: Vec<bool>,
    pos: Vec<usize>,
}

fn place(b: &mut Board, row: usize, count: &mut usize, first: &mut Option<Vec<usize>>) {
    if row == b.n {
        *count += 1;
        if first.is_none() {
            *first = Some(b.pos.clone());
        }
        return;
    }
    for c in 0..b.n {
        let d1 = row + c;
        let d2 = row + (b.n - 1 - c);
        if b.cols[c] || b.diag1[d1] || b.diag2[d2] {
            continue;
        }
        b.cols[c] = true;
        b.diag1[d1] = true;
        b.diag2[d2] = true;
        b.pos.push(c);
        place(b, row + 1, count, first);
        b.pos.pop();
        b.cols[c] = false;
        b.diag1[d1] = false;
        b.diag2[d2] = false;
    }
}

fn run(n: usize) -> (usize, Option<Vec<usize>>) {
    let mut b = Board {
        n,
        cols: vec![false; n],
        diag1: vec![false; 2 * n],
        diag2: vec![false; 2 * n],
        pos: Vec::new(),
    };
    let mut count = 0;
    let mut first = None;
    place(&mut b, 0, &mut count, &mut first);
    (count, first)
}

pub fn count_n_queens(n: usize) -> usize {
    run(n).0
}

pub fn first_solution(n: usize) -> Option<Vec<String>> {
    run(n).1.map(|pos| {
        pos.iter()
            .map(|&c| (0..n).map(|i| if i == c { 'Q' } else { '.' }).collect::<String>())
            .collect()
    })
}
