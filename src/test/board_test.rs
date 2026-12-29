use super::*;

// Test pour la fonction play_move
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
}

#[test]
fn test_empty_cell() {
    let mut board = Board::new();
    assert!(board.play_move(0, 0, Cell::Empty).is_err());
}
