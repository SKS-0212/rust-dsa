use std::collections::HashSet;

fn board_with(cells: &[(usize, usize, char)]) -> Vec<Vec<char>> {
    let mut board: Vec<Vec<char>> = vec![vec!['.'; 9]; 9];
    for &(row, col, digit) in cells {
        board[row][col] = digit;
    }
    board
}
// Time: O(c^2)     Space: O(c)     <- brute
fn is_valid_sudoku_brute(board: Vec<Vec<char>>) -> bool {
    let mut filled: Vec<(usize, usize, char)> = Vec::new();

    for (row, line) in board.iter().enumerate() {
        for (col, &digit) in line.iter().enumerate() {
            if digit != '.' {
                filled.push((row, col, digit))
            }
        }
    }

    for i in 0..filled.len() {
        for j in i + 1..filled.len() {
            let (row_a, col_a, digit_a): (usize, usize, char) = filled[i];
            let (row_b, col_b, digit_b): (usize, usize, char) = filled[j];

            let box_a: usize = (row_a / 3) * 3 + col_a / 3;
            let box_b: usize = (row_b / 3) * 3 + col_b / 3;

            if digit_a == digit_b && (row_a == row_b || col_a == col_b || box_a == box_b) {
                return false;
            }
        }
    }

    true
}

// Time: O(c)       Space: O(c)     <- optimal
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
    let board: Vec<Vec<char>> = board_with(&[(0, 0, '5'), (2, 2, '5')]);
    println!("brute: {}", is_valid_sudoku_brute(board.clone()));
    println!("optimal: {}", is_valid_sudoku_optimal(board.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(cells: &[(usize, usize, char)], expected: bool) {
        let board: Vec<Vec<char>> = board_with(cells);
        assert_eq!(is_valid_sudoku_brute(board.clone()), expected, "brute");
        assert_eq!(is_valid_sudoku_optimal(board.clone()), expected, "optimal");
    }

    #[test]
    fn empty_board() {
        check(&[], true);
    }

    #[test]
    fn same_digit_no_clash() {
        check(&[(0, 0, '5'), (4, 4, '5'), (8, 8, '5')], true);
    }

    #[test]
    fn different_digits_in_one_row() {
        check(&[(0, 0, '5'), (0, 1, '3')], true);
    }

    #[test]
    fn same_row() {
        check(&[(0, 0, '5'), (0, 8, '5')], false);
    }

    #[test]
    fn same_column() {
        check(&[(0, 0, '5'), (8, 0, '5')], false);
    }

    #[test]
    fn same_box() {
        check(&[(0, 0, '5'), (2, 2, '5')], false);
    }
}
