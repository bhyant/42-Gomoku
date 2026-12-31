use crate::board::{Board, Cell, BOARD_SIZE};
use macroquad::prelude::*;

pub const MARGIN: f32 = 40.0;
pub const SPACING: f32 = 30.0;

pub fn draw_board(board: &Board) {
    let last_position = MARGIN + (BOARD_SIZE - 1) as f32 * SPACING;

    for index in 0..BOARD_SIZE {
        let position = MARGIN + index as f32 * SPACING;
        draw_line(MARGIN, position, last_position, position, 2.0, BLACK);
        draw_line(position, MARGIN, position, last_position, 2.0, BLACK);
    }

    for y in 0..BOARD_SIZE {
        for x in 0..BOARD_SIZE {
            let center_x = MARGIN + x as f32 * SPACING;
            let center_y = MARGIN + y as f32 * SPACING;

            match board.get_cell(x, y) {
                Some(Cell::Black) => draw_circle(center_x, center_y, 11.0, BLACK),
                Some(Cell::White) => draw_circle(center_x, center_y, 11.0, WHITE),
                _ => {}
            }
        }
    }
}

pub fn draw_last_move(x: usize, y: usize) {
    let center_x = MARGIN + x as f32 * SPACING;
    let center_y = MARGIN + y as f32 * SPACING;
    draw_circle(center_x, center_y, 4.0, RED);
}
