mod board;
mod game;
mod graphics;

use board::{Cell, GameState, MoveError, BOARD_SIZE};
use game::Game;
use graphics::{MARGIN, SPACING};
use macroquad::prelude::*;

#[macroquad::main("Gomoku")]
async fn main() {
    let mut game = Game::new();
    let mut last_error: Option<MoveError> = None;
    loop {
        if is_key_pressed(KeyCode::R) {
            game = Game::new();
            last_error = None;
        }
        handle_click(&mut game, &mut last_error);

        clear_background(Color::from_rgba(222, 184, 135, 255));
        graphics::draw_board(game.board());
        if let Some((x, y)) = game.last_move() {
            graphics::draw_last_move(x, y);
        }
        draw_text(
            format!(
                "Noir : {} paire(s)",
                game.board().captured_pairs(Cell::Black)
            ),
            600.0,
            30.0,
            20.0,
            BLACK,
        );
        draw_text(
            format!(
                "Blanc : {} paire(s)",
                game.board().captured_pairs(Cell::White)
            ),
            600.0,
            55.0,
            20.0,
            BLACK,
        );
        if let Some(error) = last_error {
            draw_text(error.error_message(), 600.0, 120.0, 16.0, RED);
        }
        draw_text("R : rejouer", 600.0, 575.0, 20.0, BLACK);
        let message = match game.state() {
            GameState::Playing => {
                if game.current_player() == Cell::Black {
                    "Tour du Joueur Noir"
                } else {
                    "Tour du Joueur Blanc"
                }
            }
            GameState::Winner(Cell::Black) => "Noir a gagne",
            GameState::Winner(_) => "Blanc a gagne",
            GameState::Draw => "Match nul",
        };
        let color = if game.state() == GameState::Playing {
            BLACK
        } else {
            RED
        };
        draw_text(message, 40.0, 20.0, 30.0, color);
        next_frame().await;
    }
}

fn handle_click(game: &mut Game, last_error: &mut Option<MoveError>) {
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
    *last_error = game.play(x, y).err();
}
