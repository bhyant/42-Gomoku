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
            if cell != Cell::Empty && self.cells[y][x] != Cell::Empty {
                return Err("Cell is already occupied");
            }
            self.cells[y][x] = cell;
            Ok(())
        } else {
            Err("Coordinates out of bounds")
        }
    }

    pub fn has_won(&self, cell: Cell) -> bool {
        for y in 0..19 {
            for x in 0..19 {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }

                if self.count_direction(x, y, 1, 0, cell) >= 5
                    || self.count_direction(x, y, 0, 1, cell) >= 5
                    || self.count_direction(x, y, 1, 1, cell) >= 5
                    || self.count_direction(x, y, 1, -1, cell) >= 5
                {
                    return true;
                }
            }
        }
        false
    }

    fn count_direction(&self, x: usize, y: usize, dx: isize, dy: isize, cell: Cell) -> usize {
        let mut count = 1;
        let mut current_x = x as isize + dx;
        let mut current_y = y as isize + dy;

        while current_x >= 0
            && current_x < 19
            && current_y >= 0
            && current_y < 19
            && self.get_cell(current_x as usize, current_y as usize) == Some(cell)
        {
            count += 1;
            current_x += dx;
            current_y += dy;
        }

        count
    }
}