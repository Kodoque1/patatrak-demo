// Generated offline by the solver of src/lib.rs (tests::export).
// APK grids left out: they cannot be won with these rules.
// 21, 22, 35, 45, 51, 70, 71, 72 (APK numbers).
pub const PLAYABLE: [usize; 73] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 36, 37, 38, 39, 40, 41, 42, 43, 45, 46, 47, 48, 49, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 72, 73, 74, 75, 76, 77, 78, 79, 80];

// For each playable level, a winning sequence of (row, column, to the right).
// Empty when the solver found none within its budget.
pub const SOLUTIONS: [&[(u8, u8, bool)]; 73] = [
    // APK 1
    &[(10, 4, false), (10, 3, false), (10, 0, true), (10, 1, true)],
    // APK 2
    &[(2, 0, true), (2, 1, true)],
    // APK 3
    &[(7, 3, false), (9, 2, false), (10, 1, false), (8, 3, false), (2, 0, true), (2, 1, true), (8, 2, true), (8, 3, true), (8, 0, true), (9, 0, true), (9, 1, true), (10, 1, true), (10, 0, true), (10, 1, true), (8, 2, true), (8, 3, true)],
    // APK 4
    &[(7, 1, false), (11, 0, true), (9, 2, false), (6, 1, false), (11, 0, true), (9, 1, true), (9, 2, true), (8, 1, true), (9, 2, false)],
    // APK 5
    &[(2, 2, false), (3, 2, true), (7, 3, true), (9, 4, false), (7, 3, true), (9, 4, false), (7, 3, false), (7, 2, false), (6, 1, false), (9, 0, true), (6, 1, false), (9, 0, true), (7, 1, true), (7, 2, true)],
    // APK 6
    &[(2, 3, false), (1, 2, true), (9, 3, false), (6, 1, true), (6, 2, true), (9, 2, false), (10, 3, true), (5, 3, true), (6, 3, true), (2, 3, true), (9, 1, false), (10, 1, false), (7, 1, false), (2, 1, false), (2, 2, false), (2, 1, false), (10, 0, true), (10, 1, true)],
    // APK 7
    &[(8, 0, true), (7, 1, true), (9, 0, true), (9, 0, true), (7, 3, false), (7, 2, false), (7, 3, false), (7, 2, false), (9, 4, false), (7, 3, false), (2, 2, true), (4, 2, true), (8, 4, false), (9, 4, false), (4, 1, true), (7, 2, true), (5, 1, true), (7, 2, true), (4, 1, false), (9, 0, true), (7, 1, true), (5, 1, true), (6, 1, true), (2, 3, false), (4, 2, true), (5, 3, false), (5, 2, false), (5, 2, true), (6, 2, true), (7, 2, true), (4, 3, true), (9, 4, false), (6, 3, true), (4, 3, true), (5, 3, true), (7, 3, false), (7, 2, false), (9, 1, false), (4, 3, false), (7, 2, false), (9, 1, false), (6, 3, false), (7, 2, false), (9, 1, false)],
    // APK 8
    &[(1, 1, false), (1, 3, true), (5, 1, true), (7, 3, false), (3, 3, false), (0, 0, true), (1, 1, true), (7, 4, false), (7, 3, false), (5, 3, false), (5, 0, true), (5, 1, true), (1, 0, true), (1, 1, true), (7, 1, true), (7, 0, true), (3, 4, false), (3, 3, false), (7, 1, true), (3, 1, true), (1, 4, false), (1, 3, false), (3, 0, true), (3, 1, true), (1, 4, false), (1, 3, false), (5, 4, false), (5, 3, false)],
    // APK 9
    &[(1, 4, false), (1, 3, false), (2, 2, false), (4, 1, false), (10, 0, true), (10, 1, true), (10, 2, true), (10, 3, true), (2, 3, false), (2, 2, false), (4, 1, false), (10, 0, true), (10, 1, true), (10, 2, true), (3, 2, false), (4, 1, false), (10, 0, true), (10, 1, true)],
    // APK 10
    &[],
    // APK 11
    &[],
    // APK 12
    &[(7, 4, false), (10, 4, false), (10, 0, true), (10, 1, true), (10, 3, false), (7, 3, false), (6, 2, false), (7, 1, true), (7, 0, true), (9, 2, false), (7, 1, true), (1, 2, false), (7, 1, true), (1, 2, false), (7, 1, true), (10, 1, true)],
    // APK 13
    &[],
    // APK 14
    &[(10, 4, false), (10, 2, true), (10, 0, true), (9, 3, false), (10, 1, true), (10, 3, false), (9, 3, false), (10, 3, false), (9, 1, true), (10, 1, true), (3, 2, false), (3, 1, false), (6, 2, false), (7, 2, false), (6, 2, false), (6, 2, false), (7, 1, true), (8, 1, true), (9, 1, true), (10, 1, true), (3, 2, true), (3, 3, true)],
    // APK 15
    &[(9, 3, false), (10, 3, false), (9, 1, true), (10, 1, true), (0, 2, false), (8, 1, true), (7, 2, false), (8, 1, true), (5, 2, false), (8, 1, true)],
    // APK 16
    &[(2, 2, false), (3, 2, false), (7, 1, false), (9, 0, true), (10, 0, true), (7, 1, true), (10, 4, false), (8, 3, true), (10, 4, false), (6, 2, true), (7, 3, true), (10, 4, false), (7, 3, false), (7, 2, false)],
    // APK 17
    &[(10, 2, false), (9, 1, true), (10, 2, false), (10, 3, false), (9, 2, true), (9, 2, true), (8, 3, false), (10, 1, true), (9, 2, true), (10, 2, false), (9, 3, false)],
    // APK 18
    &[(9, 0, true), (8, 1, false), (9, 0, true), (1, 1, true), (9, 0, true), (7, 1, true), (9, 3, true), (8, 1, false), (10, 4, false), (9, 3, true), (10, 4, false), (9, 4, false), (1, 3, true), (9, 4, false), (7, 3, false), (1, 2, true), (1, 3, true), (9, 4, false), (7, 3, false), (1, 2, true), (1, 3, true), (8, 4, false), (7, 3, true), (8, 4, false), (7, 3, false), (9, 3, true), (10, 3, true), (3, 2, true), (10, 4, false), (9, 4, false), (1, 3, true), (8, 4, false), (7, 3, false), (10, 1, false), (10, 1, false), (4, 2, false), (4, 1, false), (9, 4, false), (7, 3, false), (8, 3, true), (9, 3, true), (3, 2, true), (10, 4, false), (9, 4, false), (1, 3, true), (9, 4, false), (7, 3, true), (9, 4, false), (7, 3, true), (9, 4, false), (7, 3, false), (10, 4, false), (3, 2, false), (7, 3, false), (4, 2, false), (4, 1, false), (4, 1, true)],
    // APK 19
    &[(2, 4, false), (9, 2, true), (2, 1, true), (4, 2, true), (9, 3, true), (9, 3, true), (2, 3, true), (2, 0, true), (2, 1, true), (4, 2, true), (4, 3, true), (9, 2, true), (9, 3, true), (5, 4, false), (5, 3, false), (5, 2, false), (5, 1, false), (6, 4, false), (4, 3, false), (5, 3, false), (2, 3, false), (6, 4, false), (5, 3, false), (6, 3, true), (5, 2, false), (5, 1, false), (6, 1, false), (4, 2, false), (6, 1, false), (4, 2, false), (6, 1, false), (5, 2, false), (6, 1, false), (2, 4, false), (2, 3, false), (5, 2, true), (6, 3, true)],
    // APK 20
    &[],
    // APK 23
    &[(10, 4, false), (10, 3, false), (10, 4, false), (10, 3, false), (10, 0, true), (10, 1, true), (10, 0, true), (10, 1, true), (2, 3, false), (2, 2, false), (3, 3, false), (3, 2, false), (3, 2, false), (3, 1, false), (10, 0, true), (10, 1, true), (3, 2, false), (3, 1, false), (10, 2, false), (10, 1, false), (10, 2, false), (10, 1, false), (10, 2, true), (10, 2, false), (10, 3, false), (10, 1, false)],
    // APK 24
    &[(10, 2, false), (10, 2, true), (8, 3, false), (9, 2, false), (10, 2, true), (6, 1, true), (10, 2, true), (1, 3, false), (1, 2, false), (0, 1, true), (1, 2, true), (6, 3, false), (9, 3, false), (10, 3, false), (10, 3, false), (6, 3, false), (10, 2, true), (10, 2, false), (1, 1, true), (7, 1, true), (8, 1, true), (10, 2, true), (8, 3, false), (8, 2, false), (10, 2, false), (7, 1, true), (10, 3, false), (6, 2, true), (10, 2, true), (9, 3, false), (10, 3, false), (8, 2, false), (10, 2, false), (7, 1, true), (7, 2, true), (1, 1, true), (1, 2, true), (7, 3, false), (7, 2, false), (1, 2, true), (7, 3, false), (1, 1, true), (1, 2, true), (7, 3, false), (10, 2, false), (7, 1, true), (8, 1, true), (9, 1, true)],
    // APK 25
    &[],
    // APK 26
    &[(10, 4, false), (9, 2, true), (10, 2, true), (10, 0, true), (10, 0, true), (3, 2, false), (4, 2, false), (10, 3, true), (9, 4, false), (10, 4, false), (8, 3, false), (8, 2, false), (6, 1, false), (10, 0, true), (8, 1, true), (8, 2, true)],
    // APK 27
    &[],
    // APK 28
    &[(6, 1, false), (10, 3, false), (10, 2, false), (2, 4, false), (1, 3, false), (1, 2, false), (3, 4, false), (1, 3, false), (1, 2, false), (1, 1, false), (6, 1, false), (9, 0, true), (9, 1, true), (8, 3, true), (10, 0, true), (10, 1, true), (10, 0, true), (10, 1, true), (10, 0, true), (8, 4, false), (7, 2, true), (8, 3, false), (7, 2, true), (7, 3, true), (8, 3, true), (7, 2, true), (7, 3, true), (9, 1, true), (8, 3, false), (9, 2, false), (7, 2, true), (8, 2, true), (7, 3, true), (8, 3, true), (8, 1, true), (10, 1, true), (10, 1, true), (8, 2, true), (8, 3, true), (2, 0, true), (0, 1, true), (1, 1, true), (2, 1, false), (0, 2, true), (1, 2, true), (1, 0, true), (3, 0, true), (3, 0, true), (0, 3, true), (3, 4, false), (0, 3, true), (3, 4, false), (1, 3, false), (1, 1, true), (1, 2, true), (1, 2, false)],
    // APK 29
    &[],
    // APK 30
    &[(10, 1, false), (10, 2, false), (10, 1, false), (8, 0, true), (5, 2, false), (10, 3, true), (10, 0, true), (10, 1, true), (10, 2, true), (10, 3, true), (8, 4, false), (8, 1, false), (3, 2, false), (5, 1, true), (5, 2, true)],
    // APK 31
    &[],
    // APK 32
    &[(9, 3, false), (9, 2, false), (9, 3, false), (8, 2, true), (4, 2, true), (4, 1, true), (4, 2, true), (9, 3, false), (8, 2, false), (9, 1, true), (8, 1, true), (7, 2, false), (8, 3, false), (9, 2, false), (8, 1, true), (7, 2, false), (8, 1, true), (7, 2, false), (8, 2, false), (9, 2, false)],
    // APK 33
    &[],
    // APK 34
    &[(3, 2, false), (7, 2, false), (3, 1, true), (3, 2, true), (7, 1, true), (3, 1, true), (3, 2, true), (1, 0, true), (3, 1, true), (7, 2, false), (7, 3, false), (3, 2, true), (7, 2, false), (7, 3, false), (7, 2, false), (3, 1, true), (3, 2, true), (7, 3, false), (7, 2, false), (3, 1, true), (3, 2, true), (7, 3, false), (7, 2, false), (3, 3, false), (7, 3, false), (7, 2, true), (7, 1, true), (7, 2, true), (1, 4, false), (3, 2, true), (7, 1, true), (7, 2, true), (7, 1, true), (7, 2, true), (3, 3, false), (3, 2, false), (7, 1, true), (7, 2, true), (7, 1, true), (7, 2, true), (7, 1, true), (1, 3, true), (7, 2, true), (3, 3, false), (1, 4, false), (7, 1, true), (7, 2, false), (7, 3, false), (3, 2, true), (7, 2, false), (7, 3, false), (7, 2, false), (3, 3, false), (3, 2, false), (7, 1, true), (7, 2, true), (7, 3, false), (7, 2, false)],
    // APK 36
    &[(9, 4, false), (11, 3, false), (11, 2, false), (9, 0, true), (10, 0, true), (10, 4, false), (11, 3, false), (11, 2, false)],
    // APK 37
    &[(2, 1, false), (2, 4, false), (1, 3, false), (5, 2, false), (9, 1, false), (1, 0, true), (2, 1, true), (5, 2, true), (10, 0, true), (10, 0, true), (2, 0, true), (8, 1, true), (8, 2, true), (10, 3, true), (9, 4, false), (10, 4, false), (8, 3, false), (8, 2, false), (2, 1, true), (5, 2, false), (2, 3, false), (5, 2, true)],
    // APK 38
    &[],
    // APK 39
    &[],
    // APK 40
    &[(8, 1, true), (8, 2, true), (3, 3, false), (3, 2, false), (9, 1, true), (9, 2, true), (5, 0, true), (9, 2, false), (4, 1, true), (9, 1, true), (9, 3, false), (5, 4, false), (9, 2, true), (9, 2, false), (4, 3, false), (5, 1, false), (9, 1, true), (2, 2, false), (5, 0, true), (8, 1, true), (8, 2, true), (2, 3, false), (2, 2, false), (8, 1, true), (8, 2, true), (9, 1, true), (5, 3, true), (5, 4, false), (2, 2, false), (9, 1, true)],
    // APK 41
    &[(10, 0, true), (10, 1, true), (8, 0, true), (7, 2, false), (7, 2, false), (10, 4, false), (10, 3, false), (7, 3, false), (8, 2, false), (8, 3, false), (9, 1, false), (8, 2, false), (10, 1, false), (8, 0, true), (10, 4, false), (8, 1, true), (8, 2, true), (10, 4, false), (8, 0, true), (8, 1, true), (8, 2, true), (9, 0, true), (7, 1, false), (9, 0, true), (8, 1, true), (8, 2, true), (10, 3, true), (9, 4, false), (10, 4, false), (8, 3, false), (8, 2, false), (7, 1, false), (10, 0, true), (10, 0, true), (7, 1, false), (10, 0, true), (8, 1, true), (8, 2, true)],
    // APK 42
    &[],
    // APK 43
    &[],
    // APK 44
    &[],
    // APK 46
    &[(2, 3, false), (2, 2, false), (6, 3, false), (9, 3, false), (10, 1, true), (2, 2, false), (7, 1, true), (2, 2, true), (4, 4, false), (4, 3, false), (2, 1, false), (4, 2, false), (4, 1, false), (4, 2, true), (3, 4, false), (6, 2, true), (2, 3, false), (2, 2, false), (6, 3, false), (4, 1, true), (4, 3, false), (3, 2, false), (1, 0, true), (3, 1, true), (4, 2, true), (3, 3, false), (3, 2, false), (3, 1, false), (0, 0, true), (3, 1, false), (4, 2, true), (6, 2, true), (9, 2, true), (7, 2, false)],
    // APK 47
    &[],
    // APK 48
    &[(1, 3, false), (1, 1, true), (10, 2, false), (5, 2, false), (5, 2, false), (10, 3, false), (10, 2, false), (5, 2, false), (5, 2, true), (10, 3, false), (9, 1, true), (10, 1, true)],
    // APK 49
    &[],
    // APK 50
    &[],
    // APK 52
    &[(7, 1, false), (10, 0, true), (7, 1, false), (10, 0, true), (7, 1, false), (10, 0, true), (7, 3, true), (10, 4, false), (7, 1, true), (7, 2, true), (6, 3, true), (10, 4, false), (6, 3, true), (10, 4, false), (7, 3, false), (7, 2, false)],
    // APK 53
    &[(4, 4, false), (8, 4, false), (9, 4, false), (10, 4, false), (0, 3, true), (4, 4, false), (0, 3, true), (4, 4, false), (8, 0, true), (9, 0, true), (1, 3, false), (1, 2, false), (7, 1, true), (10, 0, true), (7, 2, true)],
    // APK 54
    &[(3, 3, false), (3, 1, true), (10, 4, false), (5, 2, true), (5, 4, false), (8, 3, false), (8, 2, false), (10, 1, false), (5, 2, true), (6, 2, true), (1, 2, true), (7, 3, true), (10, 4, false), (7, 3, true), (10, 4, false), (8, 3, false), (8, 2, false), (10, 1, false), (5, 0, true), (10, 1, false), (3, 3, true), (5, 4, false)],
    // APK 55
    &[(4, 3, false), (1, 3, false), (0, 1, true), (10, 4, false), (7, 4, false), (10, 0, true), (10, 1, true), (10, 2, true), (7, 0, true), (10, 1, true), (10, 2, true), (4, 2, false), (3, 1, true), (4, 2, false), (3, 1, true), (10, 2, false), (6, 2, false), (7, 2, false), (4, 1, true), (7, 2, false)],
    // APK 56
    &[(7, 0, true), (8, 0, true), (10, 0, true), (10, 0, true), (8, 3, false), (8, 2, false), (9, 4, false), (10, 1, true), (10, 2, true), (8, 4, false), (8, 3, false), (8, 2, false), (10, 4, false), (10, 1, true), (10, 2, true), (8, 1, true), (8, 2, true), (8, 1, true), (8, 2, true), (2, 3, false), (2, 2, false), (10, 4, false), (10, 3, false), (9, 2, true), (10, 2, false), (9, 3, false), (7, 3, true), (9, 4, false), (5, 3, true), (9, 4, false), (2, 2, true), (8, 3, false), (8, 1, false), (9, 0, true), (5, 1, false), (9, 0, true), (2, 2, false), (8, 1, true)],
    // APK 57
    &[(10, 0, true), (3, 0, true), (3, 1, true), (10, 4, false), (3, 4, false), (3, 3, false), (9, 3, false), (9, 2, false), (9, 1, false), (10, 0, true), (9, 1, true), (9, 2, true), (9, 3, false), (9, 2, false), (9, 1, false), (7, 4, false), (7, 3, false), (7, 2, false), (10, 4, false), (9, 3, false), (9, 2, false), (10, 4, false), (7, 1, true), (7, 2, true), (5, 1, true), (8, 1, true), (8, 2, true), (5, 2, false), (5, 3, false), (5, 3, false), (5, 2, false), (5, 2, false), (7, 3, false), (7, 2, false), (2, 1, false), (9, 0, true), (2, 1, false), (9, 0, true), (2, 1, true), (4, 2, false), (5, 2, true), (9, 3, false), (3, 1, true), (8, 2, false)],
    // APK 58
    &[(8, 3, false), (7, 0, true), (3, 2, false), (4, 2, false), (8, 1, true), (7, 4, false), (8, 4, false), (7, 3, false), (7, 2, false), (5, 0, true), (8, 3, true), (5, 1, true), (7, 2, true), (8, 3, true), (8, 1, false), (7, 0, true), (7, 1, true), (8, 0, true), (7, 2, true), (7, 4, false), (7, 3, false), (8, 3, true), (5, 4, false), (5, 3, false), (7, 1, true), (5, 2, false), (7, 2, false), (5, 1, false), (7, 1, false), (7, 2, false), (7, 1, false), (8, 0, true), (7, 1, true), (4, 1, true), (5, 1, true), (8, 0, true), (7, 1, true), (8, 1, false), (5, 0, true), (5, 1, true), (7, 2, false), (8, 1, false)],
    // APK 59
    &[(11, 4, false), (11, 3, false), (11, 2, false), (11, 2, false), (11, 1, false), (10, 2, true), (11, 3, true), (10, 0, true), (10, 2, true), (10, 2, true), (10, 1, true), (11, 2, false), (11, 1, false), (10, 2, false), (11, 3, false), (11, 3, false), (11, 4, false), (11, 3, false), (10, 1, true), (11, 0, true), (11, 1, true), (11, 0, true), (11, 1, true), (5, 2, true), (11, 2, false), (11, 1, false), (11, 2, false), (11, 1, false), (11, 2, false), (10, 1, true), (11, 2, false), (10, 2, true), (10, 2, true), (11, 3, false), (11, 3, false), (10, 1, true), (11, 1, true), (10, 0, true), (11, 1, true), (11, 0, true), (11, 1, true), (5, 2, false)],
    // APK 60
    &[(9, 1, true), (6, 2, true), (6, 3, true), (9, 0, true), (9, 1, true), (9, 3, false), (5, 2, false), (6, 1, false), (9, 2, true), (9, 2, false), (9, 3, false), (9, 1, false)],
    // APK 61
    &[(4, 2, false), (8, 2, false), (8, 3, false), (4, 3, false), (5, 3, false), (7, 1, true), (8, 1, true), (3, 1, true), (4, 1, true), (5, 1, true)],
    // APK 62
    &[],
    // APK 63
    &[(9, 2, false), (3, 2, false), (4, 2, false), (5, 2, false), (10, 1, false), (9, 0, true), (10, 1, false), (10, 2, false), (10, 1, false), (11, 2, false), (10, 1, false), (7, 0, true)],
    // APK 64
    &[(1, 2, false), (10, 3, false), (4, 2, false), (4, 1, false), (1, 1, false), (2, 1, false), (2, 3, true), (11, 4, false), (11, 3, false), (11, 1, true), (10, 2, false), (10, 1, false)],
    // APK 65
    &[(5, 3, true), (11, 4, false), (11, 3, false), (11, 2, false), (7, 3, true), (11, 4, false), (11, 3, false), (11, 2, false), (7, 2, true), (6, 1, true), (7, 3, true), (11, 4, false), (11, 3, false), (5, 2, false), (7, 3, false), (11, 2, false), (2, 2, false), (6, 1, false), (6, 2, false), (9, 1, false), (7, 1, false), (11, 1, false), (11, 1, false), (6, 1, false), (7, 1, false), (3, 1, false), (10, 0, true), (11, 1, false), (6, 0, true), (7, 1, false)],
    // APK 66
    &[(5, 3, false), (5, 2, false), (10, 3, false), (9, 3, false), (8, 1, true), (10, 2, false), (10, 3, false), (10, 2, false), (10, 3, false), (10, 2, false), (3, 2, true), (9, 3, false), (2, 1, true), (6, 2, false), (2, 1, true), (6, 2, false)],
    // APK 67
    &[(10, 1, true), (9, 2, false), (9, 1, false), (10, 2, false), (5, 2, false), (5, 2, true), (10, 3, false), (9, 4, false), (9, 3, false), (9, 4, false), (9, 3, false), (10, 3, false), (6, 3, true), (6, 3, false), (1, 3, false), (9, 4, false), (9, 2, true), (5, 2, true), (10, 3, false), (10, 3, false), (6, 3, true), (9, 4, false), (10, 1, true), (10, 3, false), (6, 1, true), (9, 2, false), (6, 1, false), (6, 2, true), (6, 3, true), (9, 4, false), (10, 3, false), (1, 1, true), (5, 2, false), (10, 1, true), (10, 1, true), (6, 1, false), (9, 0, true), (10, 1, true)],
    // APK 68
    &[(1, 4, false), (11, 4, false), (9, 3, true), (11, 4, false), (10, 0, true), (0, 3, true), (2, 4, false), (1, 0, true), (0, 1, false), (1, 0, true)],
    // APK 69
    &[],
    // APK 73
    &[(0, 2, false), (4, 1, false), (6, 0, true), (6, 1, true), (5, 3, false), (6, 3, false), (7, 3, false), (1, 2, true), (7, 3, false), (2, 2, true), (7, 3, false), (3, 2, true), (7, 3, false), (5, 1, true), (6, 1, true), (7, 1, true)],
    // APK 74
    &[(5, 4, false), (7, 2, false), (8, 2, false), (5, 0, true), (5, 1, true), (8, 2, true), (7, 1, true), (7, 0, true), (9, 1, false), (8, 2, false), (7, 4, false), (7, 3, false), (7, 1, true), (7, 2, true), (7, 3, true), (8, 2, true), (8, 3, true), (10, 4, false), (9, 3, true), (10, 3, true), (9, 4, false), (10, 4, false), (8, 3, false), (8, 2, false), (9, 0, true), (10, 0, true), (9, 0, true), (10, 0, true), (7, 1, true), (8, 2, true), (7, 3, true), (10, 4, false), (7, 3, true), (10, 4, false), (8, 3, false), (8, 2, false), (5, 3, false), (8, 2, true)],
    // APK 75
    &[(4, 3, false), (4, 1, true), (1, 3, false), (1, 2, false), (1, 2, true), (1, 3, true), (5, 4, false), (5, 3, false), (9, 1, true), (0, 1, true), (9, 3, false), (1, 1, false), (5, 0, true), (5, 1, true), (1, 2, false), (1, 1, false), (5, 0, true), (5, 1, true)],
    // APK 76
    &[(10, 4, false), (10, 3, false), (4, 4, false), (3, 0, true), (0, 2, false), (4, 3, false), (3, 2, false), (4, 4, false), (4, 3, false), (9, 2, false), (9, 2, false), (6, 2, false), (10, 1, true), (10, 1, true), (10, 0, true), (10, 1, true), (7, 4, false), (7, 3, false), (7, 0, true), (6, 1, true), (7, 1, true), (3, 1, false), (4, 0, true), (4, 1, true), (4, 0, true), (6, 2, false), (7, 2, false), (6, 2, true), (7, 3, false), (6, 1, true), (7, 1, true), (4, 2, true), (4, 3, false), (3, 1, true), (4, 1, true), (1, 1, true)],
    // APK 77
    &[],
    // APK 78
    &[(3, 1, true), (8, 2, true), (4, 1, true), (8, 2, true), (5, 1, true), (8, 2, true), (5, 4, false), (5, 3, false), (8, 2, false), (5, 4, false), (5, 3, false), (8, 2, false), (5, 4, false), (5, 3, false), (8, 2, false), (9, 0, true), (3, 3, false), (8, 2, false), (4, 3, false), (8, 2, false), (5, 3, false), (8, 2, false), (9, 4, false), (3, 0, true), (5, 1, true), (8, 2, true), (4, 0, true), (5, 1, true), (8, 2, true), (5, 0, true), (5, 1, true), (8, 2, true)],
    // APK 79
    &[],
    // APK 80
    &[(10, 4, false), (2, 1, false), (2, 2, false), (6, 3, true), (10, 4, false), (7, 1, false), (9, 3, false), (9, 2, false), (9, 1, false), (2, 3, true), (10, 4, false), (9, 3, false), (8, 2, true), (9, 3, true), (10, 4, false), (9, 3, false), (9, 2, false), (9, 1, false), (10, 1, false), (4, 1, false), (2, 1, false), (9, 2, false), (10, 1, false)],
    // APK 81
    &[(8, 0, true), (8, 1, true), (8, 2, true), (8, 3, true), (7, 4, false), (7, 3, true), (8, 0, true), (8, 1, true), (8, 2, true), (7, 3, true), (7, 4, false), (8, 0, true), (8, 1, true), (8, 2, true), (8, 3, true), (8, 0, true), (8, 1, true), (8, 2, true), (10, 4, false), (10, 4, false), (9, 3, true), (7, 4, false), (10, 3, true), (8, 3, false), (8, 2, false), (8, 1, false), (8, 4, false), (8, 3, false), (8, 2, false), (8, 1, false), (10, 3, true), (9, 4, false), (10, 3, true), (10, 3, true), (8, 4, false), (9, 4, false), (10, 3, true), (9, 4, false), (10, 4, false), (8, 3, false), (8, 2, false), (8, 1, false), (8, 3, true), (9, 4, false), (8, 3, false), (8, 2, false), (8, 1, false), (8, 3, false), (8, 2, false), (8, 1, false), (8, 3, false), (8, 2, false), (8, 1, false)],
];
