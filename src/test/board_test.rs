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

//     _
// N N N N N
//     N
//     B
#[test]
fn test_breakable_five_row() {
    let mut board = Board::new();
    board.play_move(7, 11, Cell::White).unwrap();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (7, 10)],
    );
    assert!(!board.has_won(Cell::Black));
}

#[test]
fn test_breakable_five_column() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(11, 7)]);
    place(
        &mut board,
        Cell::Black,
        &[(9, 5), (9, 6), (9, 7), (9, 8), (9, 9), (10, 7)],
    );
    assert!(!board.has_won(Cell::Black));
}

#[test]
fn test_breakable_five_diagonal() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(9, 5)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 5), (6, 6), (7, 7), (8, 8), (9, 9), (8, 6)],
    );
    assert!(!board.has_won(Cell::Black));
}

#[test]
fn test_breakable_five_anti_diagonal() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(9, 9)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 8), (7, 7), (8, 6), (9, 5), (8, 8)],
    );
    assert!(!board.has_won(Cell::Black));
}

// Meme position que test_breakable_five_row, mais Noir a bouche le trou en (7, 8)
#[test]
fn test_unbreakable_five_when_hole_is_filled() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(7, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (7, 10), (7, 8)],
    );
    assert!(board.has_won(Cell::Black));
}

// La paire capturable est loin de la ligne : les 5 pierres restent
#[test]
fn test_win_with_capturable_pair_elsewhere() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0)]);
    place(
        &mut board,
        Cell::Black,
        &[(1, 0), (2, 0), (5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    assert!(board.has_won(Cell::Black));
}

// Une ligne cassable en y = 9, une ligne solide en y = 15
#[test]
fn test_win_with_second_solid_line() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(7, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (7, 10)],
    );
    place(
        &mut board,
        Cell::Black,
        &[(5, 15), (6, 15), (7, 15), (8, 15), (9, 15)],
    );
    assert!(board.has_won(Cell::Black));
}

// 6 alignees : Blanc peut prendre la derniere, il en reste 5
#[test]
fn test_win_six_with_last_stone_capturable() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(10, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (10, 9), (10, 10)],
    );
    assert!(board.has_won(Cell::Black));
}

#[test]
fn test_no_win_with_four_pairs() {
    let mut board = Board::new();
    board.captured_pairs = [4, 0];
    assert!(!board.has_won(Cell::Black));
}

// Test de can_be_captured

// B N N _ : chaque pierre voit la paire dans un sens different
#[test]
fn test_can_be_captured() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0)]);
    place(&mut board, Cell::Black, &[(1, 0), (2, 0)]);
    assert!(board.can_be_captured(1, 0, Cell::Black));
    assert!(board.can_be_captured(2, 0, Cell::Black));
}

// _ N N _
#[test]
fn test_cannot_be_captured_without_opponent() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(1, 0), (2, 0)]);
    assert!(!board.can_be_captured(1, 0, Cell::Black));
}

// B N N B : les deux bouts sont deja pris
#[test]
fn test_cannot_be_captured_when_both_ends_taken() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0), (3, 0)]);
    place(&mut board, Cell::Black, &[(1, 0), (2, 0)]);
    assert!(!board.can_be_captured(1, 0, Cell::Black));
}

// B N N N _
#[test]
fn test_cannot_capture_three_stones() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0)]);
    place(&mut board, Cell::Black, &[(1, 0), (2, 0), (3, 0)]);
    for x in [1, 2, 3] {
        assert!(!board.can_be_captured(x, 0, Cell::Black));
    }
}

// La ligne peut aussi etre cassee par ses extremites, en x = 5 ou x = 9
#[test]
fn test_breakable_five_by_its_ends() {
    for x in [5, 9] {
        let mut board = Board::new();
        place(&mut board, Cell::White, &[(x, 11)]);
        place(
            &mut board,
            Cell::Black,
            &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (x, 10)],
        );
        assert!(!board.has_won(Cell::Black));
    }
}

// Test de has_five

// Ligne cassable : il y a bien 5 pierres, mais ce n'est pas encore gagne
#[test]
fn test_has_five_even_if_breakable() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(7, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (7, 10)],
    );
    assert!(board.has_five(Cell::Black));
    assert!(!board.has_won(Cell::Black));
}

#[test]
fn test_has_five_needs_five_stones() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9), (8, 9)]);
    assert!(!board.has_five(Cell::Black));
}

// Test de winner_after : le parametre est le joueur qui vient de jouer

// Noir a 5 pierres en y = 9, mais Blanc peut casser la ligne en jouant (7, 8)
fn breakable_five() -> Board {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(7, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (7, 10)],
    );
    board
}

#[test]
fn test_no_winner_yet_when_five_is_breakable() {
    let board = breakable_five();
    assert_eq!(board.winner_after(Cell::Black), None);
}

#[test]
fn test_black_wins_when_white_ignores_the_five() {
    let mut board = breakable_five();
    board.play_move(0, 0, Cell::White).unwrap();
    assert_eq!(board.winner_after(Cell::White), Some(Cell::Black));
}

#[test]
fn test_game_continues_when_white_breaks_the_five() {
    let mut board = breakable_five();
    board.play_move(7, 8, Cell::White).unwrap();
    assert_eq!(board.captured_pairs(Cell::White), 1);
    assert_eq!(board.winner_after(Cell::White), None);
}

// La 5e paire gagne meme si la ligne de Noir est intacte
#[test]
fn test_fifth_pair_wins_before_opponent_five() {
    let mut board = breakable_five();
    board.captured_pairs = [0, 5];
    assert_eq!(board.winner_after(Cell::White), Some(Cell::White));
}

#[test]
fn test_solid_five_wins_immediately() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    assert_eq!(board.winner_after(Cell::Black), Some(Cell::Black));
}

// 6 alignees, les deux bouts capturables : Blanc en prend un, il en reste 5
#[test]
fn test_six_wins_after_losing_one_end() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(5, 11), (10, 11)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (10, 9)],
    );
    place(&mut board, Cell::Black, &[(5, 10), (10, 10)]);
    board.play_move(5, 8, Cell::White).unwrap();
    assert_eq!(board.captured_pairs(Cell::White), 1);
    assert_eq!(board.winner_after(Cell::White), Some(Cell::Black));
}

// Test de la 5e paire capturable

// Noir a une ligne solide en y = 9, et une paire prenable en y = 0 (B N N _)
fn fifth_pair_position() -> Board {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(0, 0)]);
    place(&mut board, Cell::Black, &[(1, 0), (2, 0)]);
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    board
}

#[test]
fn test_no_winner_yet_when_fifth_pair_is_capturable() {
    let mut board = fifth_pair_position();
    board.captured_pairs = [0, 4];
    assert_eq!(board.winner_after(Cell::Black), None);
}

#[test]
fn test_five_wins_when_opponent_has_only_three_pairs() {
    let mut board = fifth_pair_position();
    board.captured_pairs = [0, 3];
    assert_eq!(board.winner_after(Cell::Black), Some(Cell::Black));
}

// B N N _ N N B : Blanc prend 2 paires d'un coup en jouant (3, 0)
fn double_capture_position() -> Board {
    let mut board = fifth_pair_position();
    place(&mut board, Cell::White, &[(6, 0)]);
    place(&mut board, Cell::Black, &[(4, 0), (5, 0)]);
    board
}

// La meme, avec une paire en colonne sous (3, 0) : Blanc en prend 3 d'un coup
fn triple_capture_position() -> Board {
    let mut board = double_capture_position();
    place(&mut board, Cell::White, &[(3, 3)]);
    place(&mut board, Cell::Black, &[(3, 1), (3, 2)]);
    board
}

// 3 paires + 2 = 5
#[test]
fn test_no_winner_yet_when_double_capture_reaches_five_pairs() {
    let mut board = double_capture_position();
    board.captured_pairs = [0, 3];
    assert_eq!(board.winner_after(Cell::Black), None);
}

// 2 paires + 3 = 5
#[test]
fn test_no_winner_yet_when_triple_capture_reaches_five_pairs() {
    let mut board = triple_capture_position();
    board.captured_pairs = [0, 2];
    assert_eq!(board.winner_after(Cell::Black), None);
}

// 2 paires + 2 = 4 : il en manque une
#[test]
fn test_five_wins_when_double_capture_is_not_enough() {
    let mut board = double_capture_position();
    board.captured_pairs = [0, 2];
    assert_eq!(board.winner_after(Cell::Black), Some(Cell::Black));
}

// Deux paires prenables, mais par deux coups differents : 3 + 1 = 4
#[test]
fn test_five_wins_when_pairs_need_two_moves() {
    let mut board = fifth_pair_position();
    place(&mut board, Cell::White, &[(0, 15)]);
    place(&mut board, Cell::Black, &[(1, 15), (2, 15)]);
    board.captured_pairs = [0, 3];
    assert_eq!(board.winner_after(Cell::Black), Some(Cell::Black));
}

#[test]
fn test_white_wins_with_double_capture() {
    let mut board = double_capture_position();
    board.captured_pairs = [0, 3];
    board.play_move(3, 0, Cell::White).unwrap();
    assert_eq!(board.captured_pairs(Cell::White), 5);
    assert_eq!(board.winner_after(Cell::White), Some(Cell::White));
}

#[test]
fn test_black_wins_when_white_ignores_the_double_capture() {
    let mut board = double_capture_position();
    board.captured_pairs = [0, 3];
    board.play_move(15, 15, Cell::White).unwrap();
    assert_eq!(board.winner_after(Cell::White), Some(Cell::Black));
}

// Blanc a 4 paires, mais aucune pierre noire n'est prenable
#[test]
fn test_five_wins_when_no_stone_is_capturable() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::Black,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    board.captured_pairs = [0, 4];
    assert_eq!(board.winner_after(Cell::Black), Some(Cell::Black));
}

#[test]
fn test_white_wins_by_taking_the_fifth_pair() {
    let mut board = fifth_pair_position();
    board.captured_pairs = [0, 4];
    board.play_move(3, 0, Cell::White).unwrap();
    assert_eq!(board.captured_pairs(Cell::White), 5);
    assert_eq!(board.winner_after(Cell::White), Some(Cell::White));
}

#[test]
fn test_black_wins_when_white_ignores_the_fifth_pair() {
    let mut board = fifth_pair_position();
    board.captured_pairs = [0, 4];
    board.play_move(15, 15, Cell::White).unwrap();
    assert_eq!(board.winner_after(Cell::White), Some(Cell::Black));
}

// Test de is_free_three

// _ _ N N N _ _
#[test]
fn test_free_three_solid() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9)]);
    assert!(board.is_free_three(6, 9, 1, 0, Cell::Black));
}

// _ N N _ N _ : le resultat est le meme depuis chacune des 3 pierres
#[test]
fn test_free_three_with_gap() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (8, 9)]);
    for x in [5, 6, 8] {
        assert!(board.is_free_three(x, 9, 1, 0, Cell::Black));
    }
}

#[test]
fn test_free_three_column() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(9, 5), (9, 6), (9, 7)]);
    assert!(board.is_free_three(9, 6, 0, 1, Cell::Black));
}

#[test]
fn test_free_three_both_diagonals() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 5), (6, 6), (7, 7)]);
    assert!(board.is_free_three(6, 6, 1, 1, Cell::Black));

    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 7), (6, 6), (7, 5)]);
    assert!(board.is_free_three(6, 6, 1, -1, Cell::Black));
}

// B N N N _ puis _ N N N B
#[test]
fn test_not_free_when_opponent_is_adjacent() {
    for white_x in [4, 8] {
        let mut board = Board::new();
        place(&mut board, Cell::White, &[(white_x, 9)]);
        place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9)]);
        assert!(!board.is_free_three(6, 9, 1, 0, Cell::Black));
    }
}

// B _ N N N _ B : la 4e pierre serait toujours collee a une blanche
#[test]
fn test_not_free_when_no_room_for_open_four() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(3, 9), (9, 9)]);
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9)]);
    assert!(!board.is_free_three(6, 9, 1, 0, Cell::Black));
}

// _ N N B N _
#[test]
fn test_not_free_when_opponent_is_in_the_gap() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(7, 9)]);
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (8, 9)]);
    assert!(!board.is_free_three(6, 9, 1, 0, Cell::Black));
}

#[test]
fn test_not_free_against_edge() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(0, 9), (1, 9), (2, 9)]);
    assert!(!board.is_free_three(1, 9, 1, 0, Cell::Black));
}

#[test]
fn test_two_stones_are_not_a_free_three() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9)]);
    assert!(!board.is_free_three(6, 9, 1, 0, Cell::Black));
}

// Test du double-trois : jouer (9, 9) cree un trois en ligne et un en colonne
const CROSS: [(usize, usize); 4] = [(7, 9), (8, 9), (9, 7), (9, 8)];

#[test]
fn test_double_three_is_forbidden() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &CROSS);
    assert!(board.play_move(9, 9, Cell::Black).is_err());
    assert_eq!(board.get_cell(9, 9), Some(Cell::Empty));
}

#[test]
fn test_double_three_is_forbidden_for_white() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &CROSS);
    assert!(board.play_move(9, 9, Cell::White).is_err());
}

// Trois en ligne, en colonne et en diagonale a la fois
#[test]
fn test_triple_three_is_forbidden() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &CROSS);
    place(&mut board, Cell::Black, &[(10, 10), (11, 11)]);
    assert!(board.play_move(9, 9, Cell::Black).is_err());
}

#[test]
fn test_single_free_three_is_allowed() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(7, 9), (8, 9)]);
    assert!(board.play_move(9, 9, Cell::Black).is_ok());
    assert_eq!(board.get_cell(9, 9), Some(Cell::Black));
}

// Blanc en (6, 9) bloque le trois en ligne : il n'en reste qu'un
#[test]
fn test_double_three_is_allowed_when_one_is_blocked() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(6, 9)]);
    place(&mut board, Cell::Black, &CROSS);
    assert!(board.play_move(9, 9, Cell::Black).is_ok());
}

// Exception du sujet : le coup capture (10, 10) et (11, 11)
#[test]
fn test_double_three_is_allowed_when_capturing() {
    let mut board = Board::new();
    place(&mut board, Cell::White, &[(10, 10), (11, 11)]);
    place(&mut board, Cell::Black, &CROSS);
    place(&mut board, Cell::Black, &[(12, 12)]);
    assert!(board.play_move(9, 9, Cell::Black).is_ok());
    assert_eq!(board.get_cell(9, 9), Some(Cell::Black));
    assert_eq!(board.captured_pairs(Cell::Black), 1);
}

// Jouer (9, 9) aligne cinq en ligne, mais cree un trois en colonne et un en diagonale
// Le sujet n'exempte que la capture : le coup reste interdit
#[test]
fn test_double_three_is_forbidden_even_with_five() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(5, 9), (6, 9), (7, 9), (8, 9)]);
    place(
        &mut board,
        Cell::Black,
        &[(9, 10), (9, 11), (10, 10), (11, 11)],
    );
    assert_eq!(
        board.play_move(9, 9, Cell::Black),
        Err(MoveError::DoubleThree)
    );
    assert_eq!(board.get_cell(9, 9), Some(Cell::Empty));
}

// N N _ x _ N N : deux trois sur la meme ligne, mais Blanc bloque les deux en un coup
// Ce n'est donc pas un double-trois
#[test]
fn test_two_threes_on_the_same_line_are_allowed() {
    let mut board = Board::new();
    place(&mut board, Cell::Black, &[(4, 9), (5, 9), (9, 9), (10, 9)]);
    assert!(board.play_move(7, 9, Cell::Black).is_ok());
    assert!(board.is_free_three(7, 9, 1, 0, Cell::Black));

    board.play_move(6, 9, Cell::White).unwrap();
    assert!(!board.is_free_three(7, 9, 1, 0, Cell::Black));
}

// Test de l'etat de la partie

// Plateau plein, sans alignement de cinq : N N B B N N ... decale a chaque ligne
fn full_board() -> Board {
    let mut board = Board::new();
    for y in 0..BOARD_SIZE {
        for x in 0..BOARD_SIZE {
            let cell = if (x / 2 + y) % 2 == 0 {
                Cell::Black
            } else {
                Cell::White
            };
            board.set_cell(x, y, cell).unwrap();
        }
    }
    board
}

#[test]
fn test_state_is_playing_after_first_move() {
    let mut board = Board::new();
    board.play_move(9, 9, Cell::Black).unwrap();
    assert_eq!(board.state_after(Cell::Black), GameState::Playing);
}

#[test]
fn test_state_is_winner_with_five() {
    let mut board = Board::new();
    place(
        &mut board,
        Cell::White,
        &[(5, 9), (6, 9), (7, 9), (8, 9), (9, 9)],
    );
    assert_eq!(
        board.state_after(Cell::White),
        GameState::Winner(Cell::White)
    );
}

#[test]
fn test_state_is_draw_when_board_is_full() {
    let board = full_board();
    assert_eq!(board.state_after(Cell::Black), GameState::Draw);
    assert_eq!(board.state_after(Cell::White), GameState::Draw);
}

// Une seule case vide : la partie continue
#[test]
fn test_state_is_playing_with_one_empty_cell() {
    let mut board = full_board();
    board.cells[9][9] = Cell::Empty;
    assert_eq!(board.state_after(Cell::Black), GameState::Playing);
}

// Le dernier coup remplit le plateau et aligne cinq : victoire, pas egalite
#[test]
fn test_five_on_full_board_is_not_a_draw() {
    let mut board = full_board();
    board.cells[9][5..10].fill(Cell::Black);
    assert_eq!(
        board.state_after(Cell::Black),
        GameState::Winner(Cell::Black)
    );
}
