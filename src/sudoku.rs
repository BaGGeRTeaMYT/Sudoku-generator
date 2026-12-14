use rand::seq::SliceRandom;
use rand::Rng;

pub const SIZE: usize = 9;
pub type Board = [[u8; SIZE]; SIZE];

#[derive(Clone, Debug)]
pub struct Puzzle {
    pub board: Board,
    pub solution: Board,
}

pub fn generate_puzzle() -> Puzzle {
    let mut rng = rand::thread_rng();
    let mut solution = base_board();

    let mut bands = [0, 1, 2];
    bands.shuffle(&mut rng);
    let mut row_order = Vec::with_capacity(SIZE);
    for band in bands {
        let mut rows = [0, 1, 2];
        rows.shuffle(&mut rng);
        row_order.extend(rows.map(|row| band * 3 + row));
    }

    let mut stacks = [0, 1, 2];
    stacks.shuffle(&mut rng);
    let mut col_order = Vec::with_capacity(SIZE);
    for stack in stacks {
        let mut cols = [0, 1, 2];
        cols.shuffle(&mut rng);
        col_order.extend(cols.map(|col| stack * 3 + col));
    }

    let mut digits = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    digits.shuffle(&mut rng);
    let transpose = rng.gen_bool(0.5);
    let mut shuffled = [[0; SIZE]; SIZE];
    for row in 0..SIZE {
        for col in 0..SIZE {
            let (source_row, source_col) = if transpose {
                (col_order[col], row_order[row])
            } else {
                (row_order[row], col_order[col])
            };
            shuffled[row][col] = digits[(solution[source_row][source_col] - 1) as usize];
        }
    }
    solution = shuffled;

    let mut board = solution;
    let mut positions: Vec<_> = (0..SIZE * SIZE).collect();
    positions.shuffle(&mut rng);
    for position in positions {
        let row = position / SIZE;
        let col = position % SIZE;
        let value = board[row][col];
        board[row][col] = 0;
        if count_solutions(&mut board, 2) != 1 {
            board[row][col] = value;
        }
    }

    Puzzle { board, solution }
}

fn base_board() -> Board {
    let mut board = [[0; SIZE]; SIZE];
    for (row, cells) in board.iter_mut().enumerate() {
        let shift = (row % 3) * 3 + row / 3;
        for (col, value) in cells.iter_mut().enumerate() {
            *value = ((col + shift) % SIZE + 1) as u8;
        }
    }
    board
}

pub fn candidates(board: &Board, row: usize, col: usize) -> u16 {
    if board[row][col] != 0 {
        return 0;
    }

    let mut used = 0u16;
    for value in &board[row] {
        if *value != 0 {
            used |= 1 << value;
        }
    }
    for cells in board {
        if cells[col] != 0 {
            used |= 1 << cells[col];
        }
    }

    let box_row = row / 3 * 3;
    let box_col = col / 3 * 3;
    for cells in board.iter().skip(box_row).take(3) {
        for value in cells.iter().skip(box_col).take(3) {
            if *value != 0 {
                used |= 1 << value;
            }
        }
    }
    0b11_1111_1110 & !used
}

#[cfg(test)]
fn is_valid_placement(board: &Board, row: usize, col: usize, value: u8) -> bool {
    value > 0 && value <= 9 && candidates(board, row, col) & (1 << value) != 0
}

fn count_solutions(board: &mut Board, limit: u8) -> u8 {
    let mut best_cell = None;
    let mut best_candidates = 0;
    let mut fewest_candidates = 10;

    for row in 0..SIZE {
        for col in 0..SIZE {
            if board[row][col] != 0 {
                continue;
            }
            let options = candidates(board, row, col);
            let count = options.count_ones();
            if count == 0 {
                return 0;
            }
            if count < fewest_candidates {
                best_cell = Some((row, col));
                best_candidates = options;
                fewest_candidates = count;
                if count == 1 {
                    break;
                }
            }
        }
        if fewest_candidates == 1 {
            break;
        }
    }

    let Some((row, col)) = best_cell else {
        return 1;
    };

    let mut total = 0;
    for value in 1..=9 {
        if best_candidates & (1 << value) == 0 {
            continue;
        }
        board[row][col] = value;
        total += count_solutions(board, limit - total);
        board[row][col] = 0;
        if total >= limit {
            return total;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_puzzle_has_a_unique_solution() {
        let puzzle = generate_puzzle();
        let mut candidate = puzzle.board;
        assert_eq!(count_solutions(&mut candidate, 2), 1);
        assert_eq!(puzzle.solution.iter().flatten().filter(|&&n| n == 0).count(), 0);

        for row in 0..SIZE {
            for col in 0..SIZE {
                if puzzle.board[row][col] != 0 {
                    assert_eq!(puzzle.board[row][col], puzzle.solution[row][col]);
                }
            }
        }
    }

    #[test]
    fn base_board_is_a_valid_completed_solution() {
        let board = base_board();
        for (index, row) in board.iter().enumerate() {
            assert_eq!(row.iter().copied().collect::<std::collections::BTreeSet<_>>().len(), SIZE);
            let column: std::collections::BTreeSet<_> =
                (0..SIZE).map(|row| board[row][index]).collect();
            assert_eq!(column.len(), SIZE);
        }
    }

    #[test]
    fn placement_validation_rejects_row_conflicts() {
        let mut board = [[0; SIZE]; SIZE];
        board[0][0] = 5;
        assert!(!is_valid_placement(&board, 0, 1, 5));
        assert!(is_valid_placement(&board, 0, 1, 4));
    }
}
