use super::*;

// Pose plusieurs pierres d'un meme joueur, dans l'ordre donne
fn place(board: &mut Board, player: Cell, positions: &[(usize, usize)]) {
    for &(x, y) in positions {
        board.play_move(x, y, player).unwrap();
    }
}

// Test de placement pour la fonction play move
#[test]
fn test_play_move_ok() {
    let mut board = Board::new();
    board.play_move(0, 0, Cell::Black).unwrap();
    assert_eq!(board.get_cell(0, 0), Some(Cell::Black));
}

#[test]
fn test_play_move_ko() {
    let mut board = Board::new();
    board.play_move(0, 0, Cell::Black).unwrap();
    assert!(board.play_move(0, 0, Cell::White).is_err());
    assert_eq!(board.get_cell(0, 0), Some(Cell::Black));
}

#[test]
fn test_invalid_pos() {
    let mut board = Board::new();
    assert!(board.play_move(19, 0, Cell::Black).is_err());
    assert!(board.play_move(0, 19, Cell::Black).is_err());
}

#[test]
fn test_empty_cell() {
    let mut board = Board::new();
    assert!(board.play_move(0, 0, Cell::Empty).is_err());
}

// Test de capture
#[test]
fn test_row_capture() {
    let mut board = Board::new();
    board.play_move(1, 0, Cell::White).unwrap();
    board.play_move(2, 0, Cell::White).unwrap();
    board.play_move(0, 0, Cell::Black).unwrap();
    board.play_move(3, 0, Cell::Black).unwrap();
    assert_eq!(board.get_cell(1, 0), Some(Cell::Empty));
    assert_eq!(board.get_cell(2, 0), Some(Cell::Empty));
    assert_eq!(board.captured_pairs(Cell::Black), 1);
    assert_eq!(board.captured_pairs(Cell::White), 0);
}

#[test]
fn test_column_capture_by_white() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(3, 6), (3, 7)]);
    place(&mut board, Cell::White, &[(3, 5), (3, 8)]);
    assert_eq!(board.get_cell(3, 6), Some(Cell::Empty));
    assert_eq!(board.get_cell(3, 7), Some(Cell::Empty));
    assert_eq!(board.captured_pairs(Cell::White), 1);
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// Diagonale qui descend vers la droite
#[test]
fn test_diagonal_capture() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(4, 4), (5, 5)]);
    place(&mut board, Cell::Black, &[(3, 3), (6, 6)]);
    assert_eq!(board.get_cell(4, 4), Some(Cell::Empty));
    assert_eq!(board.get_cell(5, 5), Some(Cell::Empty));
    assert_eq!(board.captured_pairs(Cell::Black), 1);
}

// Diagonale qui monte vers la droite
#[test]
fn test_anti_diagonal_capture() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(4, 5), (5, 4)]);
    place(&mut board, Cell::Black, &[(3, 6), (6, 3)]);
    assert_eq!(board.get_cell(4, 5), Some(Cell::Empty));
    assert_eq!(board.get_cell(5, 4), Some(Cell::Empty));
    assert_eq!(board.captured_pairs(Cell::Black), 1);
}

// N B B _ B B N : Noir joue au milieu
#[test]
fn test_double_capture() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(1, 0), (2, 0), (4, 0), (5, 0)]);
    place(&mut board, Cell::Black, &[(0, 0), (6, 0), (3, 0)]);
    for x in [1, 2, 4, 5] {
        assert_eq!(board.get_cell(x, 0), Some(Cell::Empty));
    }
    assert_eq!(board.captured_pairs(Cell::Black), 2);
}

// Noir joue toujours en (9, 9) et capture dans chacune des 8 directions
#[test]
fn test_capture_in_every_direction() {
    let lines = [
        [(8, 8), (7, 7), (6, 6)],
        [(9, 8), (9, 7), (9, 6)],
        [(10, 8), (11, 7), (12, 6)],
        [(8, 9), (7, 9), (6, 9)],
        [(10, 9), (11, 9), (12, 9)],
        [(8, 10), (7, 11), (6, 12)],
        [(9, 10), (9, 11), (9, 12)],
        [(10, 10), (11, 11), (12, 12)],
    ];
    for [first, second, end] in lines {
        let mut board = Board::new();
        place(&mut board, Cell::White, &[first, second]);
        place(&mut board, Cell::Black, &[end, (9, 9)]);
        assert_eq!(board.get_cell(first.0, first.1), Some(Cell::Empty));
        assert_eq!(board.get_cell(second.0, second.1), Some(Cell::Empty));
        assert_eq!(board.captured_pairs(Cell::Black), 1);
    }
}

#[test]
fn test_replay_on_captured_cell() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(1, 0), (2, 0)]);
    place(&mut board, Cell::Black, &[(0, 0), (3, 0)]);
    assert!(board.play_move(1, 0, Cell::White).is_ok());
    assert_eq!(board.get_cell(1, 0), Some(Cell::White));
}

// Cas ou rien ne doit etre capture

// N B N
#[test]
fn test_no_capture_single_stone() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(1, 0)]);
    place(&mut board, Cell::Black, &[(0, 0), (2, 0)]);
    assert_eq!(board.get_cell(1, 0), Some(Cell::White));
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// N B _ N : il y a un trou, ce n'est pas une paire
#[test]
fn test_no_capture_with_gap() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(2, 0)]);
    place(&mut board, Cell::Black, &[(0, 0), (3, 0)]);
    assert_eq!(board.get_cell(2, 0), Some(Cell::White));
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// N B B B N
#[test]
fn test_no_capture_three_stones() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(1, 0), (2, 0), (3, 0)]);
    place(&mut board, Cell::Black, &[(0, 0), (4, 0)]);
    for x in [1, 2, 3] {
        assert_eq!(board.get_cell(x, 0), Some(Cell::White));
    }
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// N B _ N : Blanc se place lui-meme dans la prise
#[test]
fn test_no_capture_when_moving_into_it() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(0, 0), (3, 0)]);
    place(&mut board, Cell::White, &[(1, 0), (2, 0)]);
    assert_eq!(board.get_cell(1, 0), Some(Cell::White));
    assert_eq!(board.get_cell(2, 0), Some(Cell::White));
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// Bord du plateau, puis B B N : il manque une pierre noire
#[test]
fn test_no_capture_against_edge() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0), (1, 0)]);
    place(&mut board, Cell::Black, &[(2, 0)]);
    assert_eq!(board.get_cell(0, 0), Some(Cell::White));
    assert_eq!(board.get_cell(1, 0), Some(Cell::White));
    assert_eq!(board.captured_pairs(Cell::Black), 0);
}

// Test de victoire par alignement
#[test]
fn test_win_row() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    assert!(board.has_won(Cell::Black));
    assert!(!board.has_won(Cell::White));
}

#[test]
fn test_win_column() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::White,
        &[(9, 5), (9, 6), (9, 7), (9, 8), (9, 9)],
    );
    assert!(board.has_won(Cell::White));
}

#[test]
fn test_win_diagonal() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 5), (6, 6), (7, 7), (8, 8), (9, 9)],
    );
    assert!(board.has_won(Cell::Black));
}

#[test]
fn test_win_anti_diagonal() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 8), (7, 7), (8, 6), (9, 5)],
    );
    assert!(board.has_won(Cell::Black));
}

#[test]
fn test_win_six_stones() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (10, 9)],
    );
    assert!(board.has_won(Cell::Black));
}

// Derniere colonne et dernieres lignes du plateau
#[test]
fn test_win_on_edge() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(18, 14), (18, 15), (18, 16), (18, 17), (18, 18)],
    );
    assert!(board.has_won(Cell::Black));
}

#[test]
fn test_no_win_four_stones() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9), (8, 9)]);
    assert!(!board.has_won(Cell::Black));
}

#[test]
fn test_capture_win() {
    let mut board = Board::new();
    board.captured_pairs = [5, 1];
    assert!(board.has_won(Cell::Black));
    assert!(!board.has_won(Cell::White));
}

// N N _ N N N
#[test]
fn test_no_win_with_gap() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (8, 9), (9, 9), (10, 9)],
    );
    assert!(!board.has_won(Cell::Black));
}
