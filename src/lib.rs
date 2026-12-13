mod levels;
mod solutions;

use levels::LEVELS;
use solutions::{PLAYABLE, SOLUTIONS};
use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};

const WIDTH: usize = 5;
const HEIGHT: usize = 12;
const EMPTY: u16 = 0;
const WALL: u16 = 1;
/// Last tile kind known to the web front (colored planks go from 7 to LAST_KIND).
const LAST_KIND: u8 = 17;
/// Search budgets of the solver, in distinct boards: first for the
/// shortest solution, then for any solution.
const EXACT_LIMIT: usize = 40_000;
const SOLVER_LIMIT: usize = 150_000;
/// Weight of the estimate against the moves already played in `best_first`.
const WEIGHT: u32 = 10;

type Board = [[u16; WIDTH]; HEIGHT];

fn kind(piece: u16) -> u16 {
    piece & 255
}

/// Planks: four of the same kind stacked vertically vanish.
fn colored(piece: u16) -> bool {
    kind(piece) >= 7
}

/// Fixed blocks (bloc, métal, plaque in the APK) never fall nor rise.
fn fixed(piece: u16) -> bool {
    matches!(kind(piece), 2 | 5 | 6)
}

/// Planks and grates (grille, alvéole) can be pushed sideways. Grates never vanish.
fn movable(piece: u16) -> bool {
    kind(piece) >= 3 && !fixed(piece)
}

type Grid = [[u8; WIDTH]; HEIGHT];

/// Board of the playable level `level` (an index in `PLAYABLE`).
fn load(level: usize) -> Board {
    build(&LEVELS[PLAYABLE[level]])
}

fn valid(tile: u8) -> bool {
    tile <= LAST_KIND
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
    if row >= HEIGHT || col >= WIDTH || !matches!(direction, -1 | 1) || !movable(board[row][col]) {
        return false;
    }

    let target = (col as i32 + direction) as usize;
    if target >= WIDTH || kind(board[row][target]) == WALL {
        return false;
    }

    let Some(space) = (0..=row)
        .rev()
        .take_while(|&r| !fixed(board[r][target]))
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
            if piece != EMPTY && !fixed(piece) && board[row + 1][col] == EMPTY {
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

#[derive(Debug, PartialEq)]
enum Outcome {
    /// Nothing left to clear.
    Clear,
    /// A winning sequence of `length` moves starting with `first`.
    /// `exact` is true when no shorter sequence exists.
    Solved { length: usize, first: Move, exact: bool },
    /// The whole reachable space was searched without a win.
    Impossible,
    /// The search budget ran out.
    Unknown,
}

fn won(board: &Board) -> bool {
    !board.iter().flatten().any(|&piece| colored(piece))
}

/// Each colour vanishes four planks at a time, so its count must stay a multiple of four.
fn hopeless(board: &Board) -> bool {
    let mut counts = [0u8; 256];
    for &piece in board.iter().flatten() {
        if colored(piece) {
            counts[kind(piece) as usize] += 1;
        }
    }
    counts.iter().any(|count| count % 4 != 0)
}

/// Estimate of the work left: for each colour, the planks outside the
/// column that already holds most of them.
fn distance(board: &Board) -> u32 {
    let mut per_column = [[0u8; WIDTH]; 256];
    for line in board {
        for (col, &piece) in line.iter().enumerate() {
            if colored(piece) {
                per_column[kind(piece) as usize][col] += 1;
            }
        }
    }
    per_column
        .iter()
        .map(|columns| {
            let total: u32 = columns.iter().map(|&n| n as u32).sum();
            total - columns.iter().copied().max().unwrap_or(0) as u32
        })
        .sum()
}

/// Every board reachable in one move, settled, with the move that led there.
fn successors(board: &Board) -> impl Iterator<Item = (Board, Move)> + '_ {
    (0..HEIGHT)
        .flat_map(|row| (0..WIDTH).map(move |col| (row, col)))
        .filter(|&(row, col)| movable(board[row][col]))
        .flat_map(|(row, col)| [-1, 1].map(|direction| (row, col, direction)))
        .filter_map(|(row, col, direction)| {
            let mut next = *board;
            push(&mut next, row, col, direction).then(|| {
                settle(&mut next);
                (next, (row, col, direction))
            })
        })
}

/// Breadth-first search: shortest solution, within `limit` distinct boards.
fn breadth_first(start: &Board, limit: usize) -> Outcome {
    let mut seen = HashSet::from([shape(start)]);
    let mut queue = VecDeque::from([(*start, 0usize, None::<Move>)]);
    while let Some((board, depth, first)) = queue.pop_front() {
        for (next, step) in successors(&board) {
            let first = first.unwrap_or(step);
            if won(&next) {
                return Outcome::Solved { length: depth + 1, first, exact: true };
            }
            if hopeless(&next) || !seen.insert(shape(&next)) {
                continue;
            }
            if seen.len() > limit {
                return Outcome::Unknown;
            }
            queue.push_back((next, depth + 1, Some(first)));
        }
    }
    Outcome::Impossible
}

/// Weighted best-first search: finds a solution fast in large levels,
/// not always the shortest one.
fn best_first(start: &Board, limit: usize) -> Outcome {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut seen = HashSet::from([shape(start)]);
    let mut heap = BinaryHeap::from([(Reverse(0u32), Reverse(0usize), shape(start), (0usize, 0usize, 0i32))]);
    while let Some((_, Reverse(depth), grid, first)) = heap.pop() {
        let board = grid.map(|line| line.map(u16::from));
        for (next, step) in successors(&board) {
            let first = if depth == 0 { step } else { first };
            if won(&next) {
                return Outcome::Solved { length: depth + 1, first, exact: false };
            }
            if hopeless(&next) || !seen.insert(shape(&next)) {
                continue;
            }
            if seen.len() > limit {
                return Outcome::Unknown;
            }
            let score = (depth + 1) as u32 + WEIGHT * distance(&next);
            heap.push((Reverse(score), Reverse(depth + 1), shape(&next), first));
        }
    }
    Outcome::Impossible
}

/// Where `board` sits on the stored solution of `level`, if it does.
fn on_known_path(level: usize, board: &Board) -> Option<Outcome> {
    let path = SOLUTIONS[level];
    let target = shape(board);
    let mut replay = load(level);
    settle(&mut replay);
    for (done, &(row, col, right)) in path.iter().enumerate() {
        let first = (row as usize, col as usize, if right { 1 } else { -1 });
        if shape(&replay) == target {
            return Some(Outcome::Solved { length: path.len() - done, first, exact: false });
        }
        if !push(&mut replay, first.0, first.1, first.2) {
            return None;
        }
        settle(&mut replay);
    }
    None
}

#[cfg(test)]
fn solve_board(board: &Board) -> Outcome {
    solve_level(None, board)
}

/// Shortest solution when it is cheap to find, else the stored solution of
/// the level when the board is still on it, else any solution.
fn solve_level(level: Option<usize>, board: &Board) -> Outcome {
    let mut start = *board;
    settle(&mut start);
    if won(&start) {
        return Outcome::Clear;
    }
    if hopeless(&start) {
        return Outcome::Impossible;
    }
    match breadth_first(&start, EXACT_LIMIT) {
        Outcome::Unknown => level
            .and_then(|level| on_known_path(level, &start))
            .unwrap_or_else(|| best_first(&start, SOLVER_LIMIT)),
        outcome => outcome,
    }
}

thread_local! {
    static BOARD: RefCell<Board> = RefCell::new(load(0));
    static CUSTOM: RefCell<Grid> = const { RefCell::new([[0; WIDTH]; HEIGHT]) };
    static HINT: Cell<i32> = const { Cell::new(-1) };
    static EXACT: Cell<bool> = const { Cell::new(false) };
    /// Playable level on the board, or None for a custom grid.
    static LEVEL: Cell<Option<usize>> = const { Cell::new(Some(0)) };
}

#[unsafe(no_mangle)]
pub extern "C" fn level_count() -> usize {
    PLAYABLE.len()
}

/// Number of grids taken from the APK, playable or not.
#[unsafe(no_mangle)]
pub extern "C" fn apk_count() -> usize {
    LEVELS.len()
}

/// Loads grid `index` of the APK as is, for the editor.
#[unsafe(no_mangle)]
pub extern "C" fn reset_apk(index: usize) {
    if let Some(grid) = LEVELS.get(index) {
        BOARD.with_borrow_mut(|board| *board = build(grid));
        LEVEL.set(None);
    }
}

/// Whether a winning sequence is stored for the playable level.
#[unsafe(no_mangle)]
pub extern "C" fn verified(level: usize) -> bool {
    SOLUTIONS.get(level).is_some_and(|path| !path.is_empty())
}

/// Number of a playable level in the APK, counted from 1.
#[unsafe(no_mangle)]
pub extern "C" fn apk_number(level: usize) -> usize {
    PLAYABLE.get(level).map_or(0, |index| index + 1)
}

#[unsafe(no_mangle)]
pub extern "C" fn reset(level: usize) {
    if level < PLAYABLE.len() {
        BOARD.with_borrow_mut(|board| *board = load(level));
        LEVEL.set(Some(level));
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
    LEVEL.set(None);
}

/// Solves the current board. Returns the number of moves of a solution
/// (0 when already clear), -1 when there is none and -2 when the search
/// was too large. The first move is then available through `hint`, and
/// `exact` tells whether the solution is the shortest one.
#[unsafe(no_mangle)]
pub extern "C" fn solve() -> i32 {
    let board = BOARD.with_borrow(|board| *board);
    let (result, first, exact) = match solve_level(LEVEL.get(), &board) {
        Outcome::Clear => (0, -1, true),
        Outcome::Solved { length, first: (row, col, direction), exact } => {
            (length as i32, ((row as i32) << 4) | ((col as i32) << 1) | i32::from(direction > 0), exact)
        }
        Outcome::Impossible => (-1, -1, true),
        Outcome::Unknown => (-2, -1, false),
    };
    HINT.set(first);
    EXACT.set(exact);
    result
}

/// Reference length of a playable level, cheap enough to call at its start:
/// the shortest solution when a small search finds it, else the stored one.
/// Returns -1 when none is known. `exact` tells which one it is.
#[unsafe(no_mangle)]
pub extern "C" fn reference(level: usize) -> i32 {
    if level >= PLAYABLE.len() {
        return -1;
    }
    let mut start = load(level);
    settle(&mut start);
    let (length, exact) = match breadth_first(&start, EXACT_LIMIT / 4) {
        Outcome::Solved { length, .. } => (length as i32, true),
        _ if SOLUTIONS[level].is_empty() => (-1, false),
        _ => (SOLUTIONS[level].len() as i32, false),
    };
    EXACT.set(exact);
    length
}

/// Whether the last `solve` or `reference` gave the shortest solution.
#[unsafe(no_mangle)]
pub extern "C" fn exact() -> bool {
    EXACT.get()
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

    fn apk(index: usize) -> Board {
        let mut board = build(&LEVELS[index]);
        settle(&mut board);
        board
    }

    #[test]
    fn left_out_grids_are_impossible() {
        let playable: HashSet<usize> = PLAYABLE.into_iter().collect();
        for index in (0..LEVELS.len()).filter(|index| !playable.contains(index)) {
            // Most have a colour that is not a multiple of four; 44 shuts its
            // oranges in two chambers split by a column of walls.
            let board = apk(index);
            assert!(hopeless(&board) || index == 44 || index == 50, "APK {}", index + 1);
        }
        assert_eq!(breadth_first(&apk(44), EXACT_LIMIT), Outcome::Impossible);
    }

    #[test]
    fn stored_solutions_win() {
        for (level, path) in SOLUTIONS.iter().enumerate() {
            let mut board = load(level);
            settle(&mut board);
            for &(row, col, right) in path.iter() {
                assert!(push(&mut board, row as usize, col as usize, if right { 1 } else { -1 }), "level {level}");
                settle(&mut board);
            }
            assert!(path.is_empty() || won(&board), "level {level}");
        }
    }

    #[test]
    fn hints_lead_to_a_win() {
        // Following the hints from the start wins, on the first levels.
        for level in 0..6 {
            let mut board = load(level);
            settle(&mut board);
            let mut moves = 0;
            loop {
                match solve_level(Some(level), &board) {
                    Outcome::Clear => break,
                    Outcome::Solved { first: (row, col, direction), .. } => {
                        assert!(push(&mut board, row, col, direction));
                        settle(&mut board);
                        moves += 1;
                        assert!(moves < 100, "level {level}: hints loop");
                    }
                    outcome => panic!("level {level}: {outcome:?}"),
                }
            }
        }
    }

    #[test]
    fn hint_follows_a_stored_solution() {
        // A hard level: the exact search gives up and the stored path answers.
        let level = SOLUTIONS.iter().position(|path| path.len() > 40).unwrap();
        let mut board = load(level);
        settle(&mut board);
        let (row, col, right) = SOLUTIONS[level][0];
        push(&mut board, row as usize, col as usize, if right { 1 } else { -1 });
        settle(&mut board);
        let Outcome::Solved { length, first, .. } = solve_level(Some(level), &board) else { panic!() };
        assert_eq!(length, SOLUTIONS[level].len() - 1);
        let (row, col, right) = SOLUTIONS[level][1];
        assert_eq!(first, (row as usize, col as usize, if right { 1 } else { -1 }));
    }

    #[test]
    fn rules_of_special_bricks() {
        let mut grid: Grid = [[0; WIDTH]; HEIGHT];
        grid[HEIGHT - 1] = [2, 5, 6, 2, 2];
        grid[HEIGHT - 2] = [3, 0, 1, 0, 4];
        let mut board = build(&grid);
        // Grates move and fall, walls only fall, blocks stay put.
        assert!(push(&mut board, HEIGHT - 2, 0, 1));
        assert!(!push(&mut board, HEIGHT - 2, 2, -1));
        assert!(!push(&mut board, HEIGHT - 2, 1, 1), "a wall stops a push");
        settle(&mut board);
        assert_eq!(kind(board[HEIGHT - 2][1]), 3);
        assert_eq!(kind(board[HEIGHT - 1][1]), 5);
        // Grates never vanish, even four in a column.
        let mut grid: Grid = [[0; WIDTH]; HEIGHT];
        for line in &mut grid[HEIGHT - 4..] {
            line[0] = 3;
        }
        assert_eq!(solve_board(&build(&grid)), Outcome::Clear);
    }

    #[test]
    fn impossible_and_custom_grids() {
        let mut grid: Grid = [[0; WIDTH]; HEIGHT];
        grid[HEIGHT - 1] = [2; WIDTH];
        grid[HEIGHT - 2] = [7, 7, 7, 0, 8];
        assert_eq!(solve_board(&build(&grid)), Outcome::Impossible);

        grid[HEIGHT - 2] = [7, 7, 7, 0, 7];
        for (row, line) in grid.iter().enumerate() {
            for (col, &tile) in line.iter().enumerate() {
                assert!(set_custom(row, col, tile));
            }
        }
        reset_custom();
        assert!(solve() > 0);
        assert!(exact());
        assert!(hint() >= 0);
        assert!(!set_custom(0, 0, LAST_KIND + 1));
        assert!(!set_custom(HEIGHT, 0, 7));
    }

    #[test]
    fn empty_grid_is_already_clear() {
        assert_eq!(solve_board(&build(&[[0; WIDTH]; HEIGHT])), Outcome::Clear);
    }

    /// Offline search that keeps the whole path, used to precompute solutions.
    fn path_search(start: &Board, limit: usize, weight: u32) -> Result<Vec<Move>, Outcome> {
        use std::cmp::Reverse;
        use std::collections::{BinaryHeap, HashMap};
        let root = shape(start);
        let mut parent: HashMap<Grid, (Grid, Move)> = HashMap::new();
        let mut seen = HashSet::from([root]);
        let mut heap = BinaryHeap::from([(Reverse(0u32), Reverse(0usize), root)]);
        while let Some((_, Reverse(depth), grid)) = heap.pop() {
            let board = grid.map(|line| line.map(u16::from));
            for (next, step) in successors(&board) {
                let key = shape(&next);
                if won(&next) {
                    let mut path = vec![step];
                    let mut at = grid;
                    while at != root {
                        let (before, step) = parent[&at];
                        path.push(step);
                        at = before;
                    }
                    path.reverse();
                    return Ok(path);
                }
                if hopeless(&next) || !seen.insert(key) {
                    continue;
                }
                if seen.len() > limit {
                    return Err(Outcome::Unknown);
                }
                parent.insert(key, (grid, step));
                let score = (depth + 1) as u32 + weight * distance(&next);
                heap.push((Reverse(score), Reverse(depth + 1), key));
            }
        }
        Err(Outcome::Impossible)
    }

    #[test]
    #[ignore]
    fn export() {
        let w: u32 = std::env::var("W").unwrap().parse().unwrap();
        let budget: usize = std::env::var("B").unwrap().parse().unwrap();
        for level in std::env::var("L").unwrap().split(',').map(|l| l.parse::<usize>().unwrap()) {
            let mut start = load(level);
            settle(&mut start);
            match path_search(&start, budget, w) {
                Ok(path) => println!("PATH {level} {}", path.iter().map(|(r, c, d)| format!("{r}.{c}.{}", if *d > 0 { 'd' } else { 'g' })).collect::<Vec<_>>().join(" ")),
                Err(o) => println!("PATH {level} {o:?}"),
            }
        }
    }

    #[test]
    #[ignore]
    fn survey() {
        for level in 0..LEVELS.len() {
            let t = std::time::Instant::now();
            let outcome = solve_board(&load(level));
            println!("{level}: {outcome:?} {:?}", t.elapsed());
        }
    }
}
