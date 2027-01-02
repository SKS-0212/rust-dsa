use std::collections::HashSet;

// Makes an empty board and puts in the given (row, column, digit) cells.
fn board_with(cells: &[(usize, usize, char)]) -> Vec<Vec<char>> {
    let mut board: Vec<Vec<char>> = vec![vec!['.'; 9]; 9];
    for &(row, col, digit) in cells {
        board[row][col] = digit;
    }
    board
}

// Time: O(c)       Space: O(c)
fn is_valid_sudoku_optimal(board: Vec<Vec<char>>) -> bool {
    let mut rows: HashSet<(usize, char)> = HashSet::new();
    let mut cols: HashSet<(usize, char)> = HashSet::new();
    let mut boxes: HashSet<(usize, char)> = HashSet::new();

    for (row, line) in board.iter().enumerate() {
        for (col, &digit) in line.iter().enumerate() {
            if digit == '.' {
                continue;
            }
            if !rows.insert((row, digit)) {
                return false;
            }

            if !cols.insert((col, digit)) {
                return false;
            }
            let box_number: usize = (row / 3) * 3 + col / 3;
            if !boxes.insert((box_number, digit)) {
                return false;
            }
        }
    }

    true
}

fn main() {
    println!(
        "no clash:    {}",
        is_valid_sudoku_optimal(board_with(&[(0, 0, '5'), (4, 4, '5')]))
    );
    println!(
        "same row:    {}",
        is_valid_sudoku_optimal(board_with(&[(0, 0, '5'), (0, 8, '5')]))
    );
    println!(
        "same column: {}",
        is_valid_sudoku_optimal(board_with(&[(0, 0, '5'), (8, 0, '5')]))
    );
    println!(
        "same box:    {}",
        is_valid_sudoku_optimal(board_with(&[(0, 0, '5'), (2, 2, '5')]))
    );
}
