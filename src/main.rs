mod board;
mod graphics;

use board::{Board, Cell, GameState, BOARD_SIZE};
use graphics::{MARGIN, SPACING};
use macroquad::prelude::*;

#[macroquad::main("Gomoku")]
async fn main() {
    let mut board = Board::new();
    let mut current_player = Cell::Black;
    let mut state = GameState::Playing;

    loop {
        handle_click(&mut board, &mut current_player, &mut state);

        clear_background(Color::from_rgba(222, 184, 135, 255));
        graphics::draw_board(&board);
        draw_text(
            format!("Noir : {} paire(s)", board.captured_pairs(Cell::Black)),
            600.0,
            30.0,
            20.0,
            BLACK,
        );
        draw_text(
            format!("Blanc : {} paire(s)", board.captured_pairs(Cell::White)),
            600.0,
            55.0,
            20.0,
            BLACK,
        );
        let message = match state {
            GameState::Playing => "",
            GameState::Winner(Cell::Black) => "Noir a gagne",
            GameState::Winner(_) => "Blanc a gagne",
            GameState::Draw => "Match nul",
        };
        draw_text(message, 40.0, 20.0, 30.0, RED);
        next_frame().await;
    }
}

fn handle_click(board: &mut Board, current_player: &mut Cell, state: &mut GameState) {
    if *state != GameState::Playing {
        return;
    }

    if !is_mouse_button_pressed(MouseButton::Left) {
        return;
    }

    let (mouse_x, mouse_y) = mouse_position();
    let x = ((mouse_x - MARGIN) / SPACING).round();
    let y = ((mouse_y - MARGIN) / SPACING).round();

    if x < 0.0 || x >= BOARD_SIZE as f32 || y < 0.0 || y >= BOARD_SIZE as f32 {
        return;
    }

    let (x, y) = (x as usize, y as usize);
    match board.play_move(x, y, *current_player) {
        Ok(()) => {
            let player = *current_player;
            *state = board.state_after(player);
            if *state == GameState::Playing {
                if let Some(opponent) = player.opponent() {
                    *current_player = opponent;
                }
            }
        }
        Err(error) => eprintln!("Impossible de placer la pierre : {error}"),
    }
}
