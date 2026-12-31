const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];
const CAPTURE_DIRECTIONS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

pub const BOARD_SIZE: usize = 19;
const STONES_TO_WIN: usize = 5;
const PAIRS_TO_WIN: usize = 5;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    Black,
    White,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Playing,
    Winner(Cell),
    Draw,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveError {
    CellOccupied,
    OutOfBounds,
    EmptyPlayer,
    DoubleThree,
    GameOver,
}

#[derive(Clone, Debug)]
pub struct Board {
    cells: [[Cell; BOARD_SIZE]; BOARD_SIZE],
    captured_pairs: [usize; 2],
}

impl MoveError {
    pub fn error_message(self) -> &'static str {
        match self {
            MoveError::CellOccupied => "Cell is already occupied",
            MoveError::OutOfBounds => "Coordinates out of bounds",
            MoveError::EmptyPlayer => "Cannot play with an empty cell",
            MoveError::DoubleThree => "Double-three is forbidden",
            MoveError::GameOver => "Game is Over",
        }
    }
}

impl Cell {
    pub fn opponent(self) -> Option<Cell> {
        match self {
            Cell::Black => Some(Cell::White),
            Cell::White => Some(Cell::Black),
            Cell::Empty => None,
        }
    }

    fn index(self) -> Option<usize> {
        match self {
            Cell::Black => Some(0),
            Cell::White => Some(1),
            Cell::Empty => None,
        }
    }
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[Cell::Empty; BOARD_SIZE]; BOARD_SIZE],
            captured_pairs: [0; 2],
        }
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Option<Cell> {
        if x < BOARD_SIZE && y < BOARD_SIZE {
            Some(self.cells[y][x])
        } else {
            None
        }
    }

    pub fn set_cell(&mut self, x: usize, y: usize, cell: Cell) -> Result<(), MoveError> {
        if x < BOARD_SIZE && y < BOARD_SIZE {
            if cell != Cell::Empty && self.cells[y][x] != Cell::Empty {
                return Err(MoveError::CellOccupied);
            }
            self.cells[y][x] = cell;
            Ok(())
        } else {
            Err(MoveError::OutOfBounds)
        }
    }

    pub fn play_move(&mut self, x: usize, y: usize, player: Cell) -> Result<(), MoveError> {
        let Some(opponent) = player.opponent() else {
            return Err(MoveError::EmptyPlayer);
        };
        let Some(player_index) = player.index() else {
            return Err(MoveError::EmptyPlayer);
        };
        self.set_cell(x, y, player)?;
        let mut captured = false;
        for (dx, dy) in CAPTURE_DIRECTIONS {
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
            return Err(MoveError::DoubleThree);
        }
        Ok(())
    }

    pub fn captured_pairs(&self, player: Cell) -> usize {
        let Some(player_index) = player.index() else {
            return 0;
        };
        self.captured_pairs[player_index]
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
        let Some(opponent) = cell.opponent() else {
            return false;
        };
        for (dx, dy) in CAPTURE_DIRECTIONS {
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

    fn how_many_captured_possible(&self, x: usize, y: usize, player: Cell) -> usize {
        let Some(opponent) = player.opponent() else {
            return 0;
        };
        let mut count = 0;
        for (dx, dy) in CAPTURE_DIRECTIONS {
            let first = self.cell_at(x as isize + dx, y as isize + dy);
            let second = self.cell_at(x as isize + 2 * dx, y as isize + 2 * dy);
            let third = self.cell_at(x as isize + 3 * dx, y as isize + 3 * dy);
            if first == Some(opponent) && second == Some(opponent) && third == Some(player) {
                count += 1;
            }
        }
        count
    }

    fn can_reach_five_pairs(&self, player: Cell) -> bool {
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                if self.get_cell(x, y) != Some(Cell::Empty) {
                    continue;
                }
                if self.captured_pairs(player) + self.how_many_captured_possible(x, y, player)
                    >= PAIRS_TO_WIN
                {
                    return true;
                }
            }
        }
        false
    }

    pub fn winner_after(&self, player: Cell) -> Option<Cell> {
        let opponent = player.opponent()?;
        if self.captured_pairs(player) >= PAIRS_TO_WIN {
            return Some(player);
        }
        if self.has_five(opponent) {
            return Some(opponent);
        }
        let fifth_pair = self.can_reach_five_pairs(opponent);
        if self.has_won(player) && !fifth_pair {
            return Some(player);
        }
        None
    }

    fn has_legal_move(&self, player: Cell) -> bool {
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                if self.get_cell(x, y) != Some(Cell::Empty) {
                    continue;
                }
                let mut copy = self.clone();
                if copy.play_move(x, y, player).is_ok() {
                    return true;
                }
            }
        }
        false
    }

    pub fn state_after(&self, player: Cell) -> GameState {
        if let Some(winner) = self.winner_after(player) {
            return GameState::Winner(winner);
        }
        if let Some(opponent) = player.opponent() {
            if !self.has_legal_move(opponent) {
                return GameState::Draw;
            }
        }
        GameState::Playing
    }

    fn has_five(&self, cell: Cell) -> bool {
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }
                for (dx, dy) in DIRECTIONS {
                    if self.count_direction(x, y, dx, dy, cell) >= STONES_TO_WIN {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn has_won(&self, cell: Cell) -> bool {
        if self.captured_pairs(cell) >= PAIRS_TO_WIN {
            return true;
        }
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                if self.get_cell(x, y) != Some(cell) {
                    continue;
                }
                for (dx, dy) in DIRECTIONS {
                    if self.count_direction(x, y, dx, dy, cell) >= STONES_TO_WIN {
                        let mut breakable = false;
                        for i in 0..STONES_TO_WIN as isize {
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

        while (0..BOARD_SIZE as isize).contains(&current_x)
            && (0..BOARD_SIZE as isize).contains(&current_y)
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
