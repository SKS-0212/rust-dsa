fn box_number(row: usize, col: usize) -> usize {
    (row / 3) * 3 + col / 3
}

fn main() {
    let cells: [(usize, usize); 4] = [(0, 0), (1, 5), (4, 4), (8, 2)];
    for (row, col) in cells {
        println!("row: {row}, col: {col} -> box {}", box_number(row, col));
    }
}
