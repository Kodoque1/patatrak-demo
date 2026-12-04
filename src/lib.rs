mod levels;

use levels::LEVELS;
use std::cell::RefCell;

const WIDTH: usize = 5;
const HEIGHT: usize = 12;
const EMPTY: u16 = 0;
const WALL: u16 = 1;
const BLOCK: u16 = 2;

type Board = [[u16; WIDTH]; HEIGHT];

fn kind(piece: u16) -> u16 {
    piece & 255
}

fn colored(piece: u16) -> bool {
    kind(piece) >= 7
}

fn load(level: usize) -> Board {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            let tile = LEVELS[level][row][col] as u16;
            if tile == EMPTY {
                EMPTY
            } else {
                tile | (((row * WIDTH + col + 1) as u16) << 8)
            }
        })
    })
}

fn push(board: &mut Board, row: usize, col: usize, direction: i32) -> bool {
    if row >= HEIGHT || col >= WIDTH || !matches!(direction, -1 | 1) || !colored(board[row][col]) {
        return false;
    }

    let target = (col as i32 + direction) as usize;
    if target >= WIDTH || kind(board[row][target]) == WALL {
        return false;
    }

    let Some(space) = (0..=row)
        .rev()
        .take_while(|&r| kind(board[r][target]) != BLOCK)
        .find(|&r| board[r][target] == EMPTY)
    else {
        return false;
    };

    for r in space..row {
        board[r][target] = board[r + 1][target];
    }
    board[row][target] = std::mem::take(&mut board[row][col]);
    true
}

fn step(board: &mut Board) -> u32 {
    let mut fell = false;
    for row in (0..HEIGHT - 1).rev() {
        for col in 0..WIDTH {
            let piece = board[row][col];
            if piece != EMPTY && kind(piece) != BLOCK && board[row + 1][col] == EMPTY {
                board[row + 1][col] = std::mem::take(&mut board[row][col]);
                fell = true;
            }
        }
    }
    if fell {
        return 1;
    }

    let mut cleared = false;
    for col in 0..WIDTH {
        for row in 0..=HEIGHT - 4 {
            let tile = kind(board[row][col]);
            let group = &mut board[row..row + 4];
            if tile >= 7 && group.iter().all(|line| kind(line[col]) == tile) {
                for line in group {
                    line[col] = EMPTY;
                }
                cleared = true;
            }
        }
    }
    if cleared { 2 } else { 0 }
}

thread_local! {
    static BOARD: RefCell<Board> = RefCell::new(load(0));
}

#[unsafe(no_mangle)]
pub extern "C" fn level_count() -> usize {
    LEVELS.len()
}

#[unsafe(no_mangle)]
pub extern "C" fn reset(level: usize) {
    if level < LEVELS.len() {
        BOARD.with_borrow_mut(|board| *board = load(level));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn tile(row: usize, col: usize) -> u16 {
    BOARD.with_borrow(|board| {
        board
            .get(row)
            .and_then(|line| line.get(col))
            .copied()
            .unwrap_or(EMPTY)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn move_tile(row: usize, col: usize, direction: i32) -> bool {
    BOARD.with_borrow_mut(|board| push(board, row, col, direction))
}

#[unsafe(no_mangle)]
pub extern "C" fn advance() -> u32 {
    BOARD.with_borrow_mut(step)
}

#[unsafe(no_mangle)]
pub extern "C" fn remaining() -> usize {
    BOARD.with_borrow(|board| {
        board
            .iter()
            .flatten()
            .filter(|&&piece| colored(piece))
            .count()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn original_levels_can_be_cleared() {
        for level in 0..LEVELS.len() {
            let mut board = load(level);
            settle(&mut board);
            let mut queue = VecDeque::from([board]);
            let mut seen = HashSet::from([board.map(|row| row.map(kind))]);
            loop {
                let board = queue
                    .pop_front()
                    .unwrap_or_else(|| panic!("unsolved level {level}"));
                if !board.iter().flatten().any(|&piece| colored(piece)) {
                    break;
                }
                for row in 0..HEIGHT {
                    for col in 0..WIDTH {
                        for direction in [-1, 1] {
                            let mut next = board;
                            if push(&mut next, row, col, direction) {
                                settle(&mut next);
                                if seen.insert(next.map(|row| row.map(kind))) {
                                    queue.push_back(next);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn settle(board: &mut Board) {
        while step(board) != 0 {}
    }
}
