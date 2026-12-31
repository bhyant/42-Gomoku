use super::*;

fn play_all(game: &mut Game, moves: &[(usize, usize)]) {
    for &(x, y) in moves {
        game.play(x, y).unwrap();
    }
}

fn black_wins() -> Game {
    let mut game = Game::new();
    play_all(
        &mut game,
        &[
            (5, 9),
            (0, 0),
            (6, 9),
            (2, 0),
            (7, 9),
            (4, 0),
            (8, 9),
            (6, 0),
            (9, 9),
        ],
    );
    game
}

#[test]
fn test_black_starts() {
    let game = Game::new();
    assert_eq!(game.current_player, Cell::Black);
    assert_eq!(game.state(), GameState::Playing);
}

#[test]
fn test_players_alternate() {
    let mut game = Game::new();
    game.play(9, 9).unwrap();
    assert_eq!(game.current_player, Cell::White);
    game.play(10, 9).unwrap();
    assert_eq!(game.current_player, Cell::Black);
    assert_eq!(game.board().get_cell(9, 9), Some(Cell::Black));
    assert_eq!(game.board().get_cell(10, 9), Some(Cell::White));
}

#[test]
fn test_refused_move_keeps_the_turn() {
    let mut game = Game::new();
    game.play(9, 9).unwrap();
    assert!(game.play(9, 9).is_err());
    assert!(game.play(19, 0).is_err());
    assert_eq!(game.current_player, Cell::White);
    assert_eq!(game.state(), GameState::Playing);
}

#[test]
fn test_five_ends_the_game() {
    let game = black_wins();
    assert_eq!(game.state(), GameState::Winner(Cell::Black));
}

#[test]
fn test_no_move_after_the_end() {
    let mut game = black_wins();
    assert!(game.play(15, 15).is_err());
    assert_eq!(game.board().get_cell(15, 15), Some(Cell::Empty));
    assert_eq!(game.state(), GameState::Winner(Cell::Black));
}

fn breakable_five() -> Game {
    let mut game = Game::new();
    play_all(
        &mut game,
        &[
            (5, 9),
            (7, 11),
            (6, 9),
            (0, 0),
            (7, 10),
            (2, 0),
            (8, 9),
            (4, 0),
            (9, 9),
            (6, 0),
            (7, 9),
        ],
    );
    game
}

#[test]
fn test_game_continues_when_the_five_is_broken() {
    let mut game = breakable_five();
    assert_eq!(game.state(), GameState::Playing);
    game.play(7, 8).unwrap();
    assert_eq!(game.board().captured_pairs(Cell::White), 1);
    assert_eq!(game.state(), GameState::Playing);
    assert_eq!(game.current_player, Cell::Black);
}

#[test]
fn test_black_wins_when_the_five_is_ignored() {
    let mut game = breakable_five();
    game.play(15, 15).unwrap();
    assert_eq!(game.state(), GameState::Winner(Cell::Black));
}
