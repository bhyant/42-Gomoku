use crate::board::{Board, Cell, GameState, MoveError};

#[derive(Clone, Debug)]
pub struct Game {
    board: Board,
    current_player: Cell,
    state: GameState,
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            current_player: Cell::Black,
            state: GameState::Playing,
        }
    }

    pub fn current_player(&self) -> Cell {
        self.current_player
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn play(&mut self, x: usize, y: usize) -> Result<(), MoveError> {
        if self.state != GameState::Playing {
            return Err(MoveError::GameOver);
        }
        self.board.play_move(x, y, self.current_player)?;
        self.state = self.board.state_after(self.current_player);
        if self.state == GameState::Playing {
            if let Some(opponent) = self.current_player.opponent() {
                self.current_player = opponent;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/game_test.rs"]
mod tests;
