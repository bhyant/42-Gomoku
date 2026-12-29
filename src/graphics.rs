use crate::board::{Board, Cell};
use macroquad::prelude::*;

const MARGIN: f32 = 40.0;
const SPACING: f32 = 30.0;

pub fn draw_board(board: &Board) {
    let last_position = MARGIN + 18.0 * SPACING;

    for index in 0..19 {
        let position = MARGIN + index as f32 * SPACING;
        draw_line(MARGIN, position, last_position, position, 2.0, BLACK);
        draw_line(position, MARGIN, position, last_position, 2.0, BLACK);
    }

    for y in 0..19 {
        for x in 0..19 {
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
