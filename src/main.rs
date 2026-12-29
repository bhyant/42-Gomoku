mod board;
mod graphics;

use board::{Board, Cell};
use macroquad::prelude::*;

const MARGIN: f32 = 40.0;
const SPACING: f32 = 30.0;

#[macroquad::main("Gomoku")]
async fn main() {
    let mut board = Board::new();
    let mut current_player = Cell::Black;
    let mut winner: Option<Cell> = None;

    loop {
        handle_click(&mut board, &mut current_player, &mut winner);

        clear_background(Color::from_rgba(222, 184, 135, 255));
        graphics::draw_board(&board);
        draw_text(
            &format!("Noir : {} paire(s)", board.captured_pairs(Cell::Black)),
            600.0,
            30.0,
            20.0,
            BLACK,
        );
        draw_text(
            &format!("Blanc : {} paire(s)", board.captured_pairs(Cell::White)),
            600.0,
            55.0,
            20.0,
            BLACK,
        );
        if let Some(player) = winner {
            let name = if player == Cell::Black {
                "Noir"
            } else {
                "Blanc"
            };
            draw_text(&format!("{name} a gagne"), 40.0, 20.0, 30.0, RED);
        }
        next_frame().await;
    }
}

fn handle_click(board: &mut Board, current_player: &mut Cell, winner: &mut Option<Cell>) {
    if winner.is_some() {
        return;
    }

    if !is_mouse_button_pressed(MouseButton::Left) {
        return;
    }

    let (mouse_x, mouse_y) = mouse_position();
    let x = ((mouse_x - MARGIN) / SPACING).round();
    let y = ((mouse_y - MARGIN) / SPACING).round();

    if x < 0.0 || x >= 19.0 || y < 0.0 || y >= 19.0 {
        return;
    }

    let (x, y) = (x as usize, y as usize);
    match board.play_move(x, y, *current_player) {
        Ok(()) => {
            let player = *current_player;
            if board.has_won(player) || board.captured_pairs(player) >= 5 {
                *winner = Some(player);
            } else {
                *current_player = if player == Cell::Black {
                    Cell::White
                } else {
                    Cell::Black
                };
            }
        }
        Err(error) => eprintln!("Impossible de placer la pierre : {error}"),
    }
}
