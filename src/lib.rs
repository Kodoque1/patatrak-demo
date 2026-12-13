mod levels;

use levels::LEVELS;
use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};

const WIDTH: usize = 5;
const HEIGHT: usize = 12;
const EMPTY: u16 = 0;
const WALL: u16 = 1;
const BLOCK: u16 = 2;
/// Last tile kind known to the web front (colored planks go from 7 to LAST_KIND).
const LAST_KIND: u8 = 17;
/// Search budget of the solver, in distinct boards.
const SOLVER_LIMIT: usize = 200_000;

type Board = [[u16; WIDTH]; HEIGHT];

fn kind(piece: u16) -> u16 {
    piece & 255
}

fn colored(piece: u16) -> bool {
    kind(piece) >= 7
}

type Grid = [[u8; WIDTH]; HEIGHT];

fn load(level: usize) -> Board {
    build(&LEVELS[level])
}

fn valid(tile: u8) -> bool {
    matches!(tile, 0..=2) || (7..=LAST_KIND).contains(&tile)
}

fn build(grid: &Grid) -> Board {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            let tile = grid[row][col] as u16;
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

fn settle(board: &mut Board) {
    while step(board) != 0 {}
}

fn shape(board: &Board) -> Grid {
    board.map(|row| row.map(|piece| kind(piece) as u8))
}

/// A move as found by the solver: row, column and direction (-1 or 1).
type Move = (usize, usize, i32);

/// Breadth-first search for the shortest winning sequence from `board`.
/// Returns `Ok(Some((length, first move)))`, `Ok(None)` when the board is
/// already clear, or `Err(true)` when no solution exists and `Err(false)`
/// when the search budget ran out.
fn solve_board(board: &Board) -> Result<Option<(usize, Move)>, bool> {
    let mut start = *board;
    settle(&mut start);
    if !start.iter().flatten().any(|&piece| colored(piece)) {
        return Ok(None);
    }
    let mut seen = HashSet::from([shape(&start)]);
    let mut queue = VecDeque::from([(start, 0usize, None::<Move>)]);
    while let Some((board, depth, first)) = queue.pop_front() {
        for row in 0..HEIGHT {
            for col in 0..WIDTH {
                if !colored(board[row][col]) {
                    continue;
                }
                for direction in [-1, 1] {
                    let mut next = board;
                    if !push(&mut next, row, col, direction) {
                        continue;
                    }
                    settle(&mut next);
                    let first = first.unwrap_or((row, col, direction));
                    if !next.iter().flatten().any(|&piece| colored(piece)) {
                        return Ok(Some((depth + 1, first)));
                    }
                    if seen.insert(shape(&next)) {
                        if seen.len() > SOLVER_LIMIT {
                            return Err(false);
                        }
                        queue.push_back((next, depth + 1, Some(first)));
                    }
                }
            }
        }
    }
    Err(true)
}

thread_local! {
    static BOARD: RefCell<Board> = RefCell::new(load(0));
    static CUSTOM: RefCell<Grid> = const { RefCell::new([[0; WIDTH]; HEIGHT]) };
    static HINT: Cell<i32> = const { Cell::new(-1) };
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

/// Writes one cell of the custom grid used by the level editor.
#[unsafe(no_mangle)]
pub extern "C" fn set_custom(row: usize, col: usize, tile: u8) -> bool {
    if row >= HEIGHT || col >= WIDTH || !valid(tile) {
        return false;
    }
    CUSTOM.with_borrow_mut(|grid| grid[row][col] = tile);
    true
}

/// Loads the custom grid on the playing board.
#[unsafe(no_mangle)]
pub extern "C" fn reset_custom() {
    let board = CUSTOM.with_borrow(build);
    BOARD.with_borrow_mut(|current| *current = board);
}

/// Solves the current board. Returns the number of moves of the shortest
/// solution (0 when already clear), -1 when there is none and -2 when the
/// search was too large. The first move is then available through `hint`.
#[unsafe(no_mangle)]
pub extern "C" fn solve() -> i32 {
    let board = BOARD.with_borrow(|board| *board);
    let (result, first) = match solve_board(&board) {
        Ok(None) => (0, -1),
        Ok(Some((length, (row, col, direction)))) => {
            (length as i32, ((row as i32) << 4) | ((col as i32) << 1) | i32::from(direction > 0))
        }
        Err(true) => (-1, -1),
        Err(false) => (-2, -1),
    };
    HINT.set(first);
    result
}

/// First move found by the last `solve`: `row << 4 | col << 1 | right`, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn hint() -> i32 {
    HINT.get()
}

#[unsafe(no_mangle)]
pub extern "C" fn last_kind() -> u8 {
    LAST_KIND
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

    #[test]
    fn original_levels_can_be_cleared() {
        for level in 0..LEVELS.len() {
            let result = solve_board(&load(level));
            assert!(matches!(result, Ok(Some(_))), "unsolved level {level}: {result:?}");
        }
    }

    #[test]
    fn hint_replays_a_shortest_solution() {
        for level in 0..LEVELS.len() {
            let mut board = load(level);
            settle(&mut board);
            let Ok(Some((mut length, _))) = solve_board(&board) else { panic!() };
            while length > 0 {
                let Ok(Some((now, (row, col, direction)))) = solve_board(&board) else { panic!() };
                assert_eq!(now, length);
                assert!(push(&mut board, row, col, direction));
                settle(&mut board);
                length -= 1;
            }
            assert!(!board.iter().flatten().any(|&piece| colored(piece)));
        }
    }

    #[test]
    fn impossible_and_custom_grids() {
        let mut grid: Grid = [[0; WIDTH]; HEIGHT];
        grid[HEIGHT - 1] = [2; WIDTH];
        grid[HEIGHT - 2] = [7, 7, 7, 0, 8];
        assert_eq!(solve_board(&build(&grid)), Err(true));

        grid[HEIGHT - 2] = [7, 7, 7, 0, 7];
        for (row, line) in grid.iter().enumerate() {
            for (col, &tile) in line.iter().enumerate() {
                assert!(set_custom(row, col, tile));
            }
        }
        reset_custom();
        assert!(solve() > 0);
        assert!(hint() >= 0);
        assert!(!set_custom(0, 0, 3));
        assert!(!set_custom(HEIGHT, 0, 7));
    }

    #[test]
    fn empty_grid_is_already_clear() {
        assert_eq!(solve_board(&build(&[[0; WIDTH]; HEIGHT])), Ok(None));
    }
}
