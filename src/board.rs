#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    Black,
    White,
}

#[derive(Debug)]
pub struct Board {
    cells: [[Cell; 19]; 19],
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[Cell::Empty; 19]; 19],
        }
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Option<Cell> {
        if x < 19 && y < 19 {
            Some(self.cells[y][x])
        } else {
            None
        }
    }

    pub fn set_cell(&mut self, x: usize, y: usize, cell: Cell) -> Result<(), &'static str> {
        if x < 19 && y < 19 {
            self.cells[y][x] = cell;
            Ok(())
        } else {
            Err("Coordinates out of bounds")
        }
    }
}