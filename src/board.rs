const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    Black,
    White,
}

#[derive(Debug)]
pub struct Board {
    cells: [[Cell; 19]; 19],
    captured_pairs: [usize; 2],
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[Cell::Empty; 19]; 19],
            captured_pairs: [0; 2],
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

    pub fn play_move(&mut self, x: usize, y: usize, player: Cell) -> Result<(), &'static str> {
        let opponent = match player {
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
            Cell::Empty => return Err("Cannot play with an empty cell"),
        };
        self.set_cell(x, y, player)?;
        let player_index = match player {
            Cell::Black => 0,
            Cell::White => 1,
            Cell::Empty => unreachable!(),
        };

        let directions = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ];
        let mut captured = false;
        for (dx, dy) in directions {
            let first = (x as isize + dx, y as isize + dy);
            let second = (x as isize + 2 * dx, y as isize + 2 * dy);
            let third = (x as isize + 3 * dx, y as isize + 3 * dy);
            if self.cell_at(first.0, first.1) == Some(opponent)
                && self.cell_at(second.0, second.1) == Some(opponent)
                && self.cell_at(third.0, third.1) == Some(player)
            {
                self.set_cell(first.0 as usize, first.1 as usize, Cell::Empty)?;
                self.set_cell(second.0 as usize, second.1 as usize, Cell::Empty)?;
                self.captured_pairs[player_index] += 1;
                captured = true;
            }
        }
        if !captured && self.is_double_three(x, y, player) {
            self.set_cell(x, y, Cell::Empty)?;
            return Err("Double-three is forbidden");
        }
        Ok(())
    }

    pub fn captured_pairs(&self, player: Cell) -> usize {
        match player {
            Cell::Black => self.captured_pairs[0],
            Cell::White => self.captured_pairs[1],
            Cell::Empty => 0,
        }
    }

    fn cell_at(&self, x: isize, y: isize) -> Option<Cell> {
        if x < 0 || y < 0 {
            return None;
        }
        self.get_cell(x as usize, y as usize)
    }

    fn is_double_three(&self, x: usize, y: usize, cell: Cell) -> bool {
        let mut count = 0;
        for (dx, dy) in DIRECTIONS {
            if self.is_free_three(x, y, dx, dy, cell) {
                count += 1;
            }
        }
        count >= 2
    }

    fn is_free_three(&self, x: usize, y: usize, dx: isize, dy: isize, cell: Cell) -> bool {
        for start in -4..=-1isize {
            let mut stone = 0;
            let mut empties = 0;
            for k in 1..=4isize {
                let step = start + k;
                let current = self.cell_at(x as isize + step * dx, y as isize + step * dy);
                if current == Some(cell) {
                    stone += 1;
                } else if current == Some(Cell::Empty) {
                    empties += 1;
                }
            }
            let first = self.cell_at(x as isize + start * dx, y as isize + start * dy);
            let last = self.cell_at(x as isize + (start + 5) * dx, y as isize + (start + 5) * dy);
            if first == Some(Cell::Empty) && last == Some(Cell::Empty) && stone == 3 && empties == 1
            {
                return true;
            }
        }
        false
    }

    fn can_be_captured(&self, x: usize, y: usize, cell: Cell) -> bool {
        let opponent = match cell {
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
            Cell::Empty => return false,
        };
        let directions = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ];
        for (dx, dy) in directions {
            let behind = self.cell_at(x as isize - dx, y as isize - dy);
            let neighbor = self.cell_at(x as isize + dx, y as isize + dy);
            let after = self.cell_at(x as isize + 2 * dx, y as isize + 2 * dy);
            if neighbor == Some(cell)
                && (behind == Some(opponent) && after == Some(Cell::Empty)
                    || behind == Some(Cell::Empty) && after == Some(opponent))
            {
                return true;
            }
        }
        false
    }

    pub fn winner_after(&self, player: Cell) -> Option<Cell> {
        let opponent = match player {
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
            Cell::Empty => return None,
        };
        if self.captured_pairs(player) >= 5 {
            return Some(player);
        }
        if self.has_five(opponent) {
            return Some(opponent);
        }
        let fifth_pair = self.captured_pairs(opponent) >= 4 && self.has_capturable_stone(player);
        if self.has_won(player) && !fifth_pair {
            return Some(player);
        }
        None
    }

    fn has_capturable_stone(&self, cell: Cell) -> bool {
        for y in 0..19 {
            for x in 0..19 {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }
                if self.can_be_captured(x, y, cell) {
                    return true;
                }
            }
        }
        false
    }

    fn has_five(&self, cell: Cell) -> bool {
        for y in 0..19 {
            for x in 0..19 {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }
                for (dx, dy) in DIRECTIONS {
                    if self.count_direction(x, y, dx, dy, cell) >= 5 {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn has_won(&self, cell: Cell) -> bool {
        if self.captured_pairs(cell) >= 5 {
            return true;
        }
        for y in 0..19 {
            for x in 0..19 {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }
                for (dx, dy) in DIRECTIONS {
                    if self.count_direction(x, y, dx, dy, cell) >= 5 {
                        let mut breakable = false;
                        for i in 0..5isize {
                            let stone_x = (x as isize + i * dx) as usize;
                            let stone_y = (y as isize + i * dy) as usize;
                            if self.can_be_captured(stone_x, stone_y, cell) {
                                breakable = true;
                            }
                        }
                        if !breakable {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn count_direction(&self, x: usize, y: usize, dx: isize, dy: isize, cell: Cell) -> usize {
        let mut count = 1;
        let mut current_x = x as isize + dx;
        let mut current_y = y as isize + dy;

        while (0..19).contains(&current_x)
            && (0..19).contains(&current_y)
            && self.get_cell(current_x as usize, current_y as usize) == Some(cell)
        {
            count += 1;
            current_x += dx;
            current_y += dy;
        }

        count
    }
}

#[cfg(test)]
#[path = "test/board_test.rs"]
mod tests;
