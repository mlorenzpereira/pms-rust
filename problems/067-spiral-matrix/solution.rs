pub fn spiral_order(matrix: &[Vec<i32>]) -> Vec<i32> {
    let mut out = Vec::new();
    if matrix.is_empty() || matrix[0].is_empty() {
        return out;
    }
    let (mut top, mut bottom) = (0usize, matrix.len());
    let (mut left, mut right) = (0usize, matrix[0].len());
    while top < bottom && left < right {
        for c in left..right {
            out.push(matrix[top][c]);
        }
        top += 1;
        for r in top..bottom {
            out.push(matrix[r][right - 1]);
        }
        right -= 1;
        if top < bottom && left < right {
            for c in (left..right).rev() {
                out.push(matrix[bottom - 1][c]);
            }
            bottom -= 1;
            for r in (top..bottom).rev() {
                out.push(matrix[r][left]);
            }
            left += 1;
        }
    }
    out
}
