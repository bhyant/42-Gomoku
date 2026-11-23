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

    loop {
        handle_click(&mut board, &mut current_player);

        clear_background(Color::from_rgba(222, 184, 135, 255));
        graphics::draw_board(&board);
        next_frame().await;
    }
}

fn handle_click(board: &mut Board, current_player: &mut Cell) {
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
    if board.get_cell(x, y) == Some(Cell::Empty) {
        match board.set_cell(x, y, *current_player) {
            Ok(()) => {
                *current_player = if *current_player == Cell::Black {
                    Cell::White
                } else {
                    Cell::Black
                };
            }
            Err(error) => eprintln!("Impossible de placer la pierre : {error}"),
        }
    }
}