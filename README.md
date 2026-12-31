*This project has been created as part of the 42 post common core by [tbhuiyan/Taj Bhuiyan] & [alyildiz/Alex Yildiz].*

# Gomoku

## Description

**Gomoku** is a strategy board game written in Rust. Two players take turns placing stones on a 19x19 board, and the
first one to align five wins. This version adds captures and a few restrictions, which make the game more balanced and
harder to master.

The final goal of the project is to build an AI able to beat human players, using a Min-Max algorithm.

> **Status:** Work in progress. The rules and the two-player mode are complete, the AI is not implemented yet.

**Key Objectives:**

* Implement the full set of rules, including the edge cases around captures.
* Search at least 10 levels deep in the game tree, in under half a second per move on average.
* Write a heuristic that is both fast and accurate.

## Features

### Game Rules

| Rule            | Behavior                                                                                 |
|-----------------|------------------------------------------------------------------------------------------|
| Alignment       | Five stones or more in a row win the game                                                |
| Capture         | Flanking exactly two opposing stones removes them from the board                         |
| Capture win     | Capturing five pairs wins the game                                                       |
| Endgame capture | Five in a row only wins if the opponent cannot break it, or win by capture, on their turn |
| Double-three    | A move creating two free-threes is forbidden, unless it captures a pair                  |
| Draw            | The game ends when the next player has no legal move left                                |

### Interface

* **Two-player mode** on the same computer.
* **Game information:** Current player, captured pairs and result of the game.
* **Last move** highlighted with a red dot.
* **Refused moves** explained on screen.

### Planned

* **AI opponent:** Min-Max with alpha-beta pruning, with a timer showing how long each move takes.
* **Move suggestion** in two-player mode.

## Instructions

### Prerequisites

* **OS:** Linux.
* **Tools:** `make` and a stable Rust toolchain, installed with [rustup](https://rustup.rs/).
* **Libraries:** X11 and OpenGL, already present on most desktop systems.
    * *Debian/Ubuntu:* `sudo apt-get install libx11-6 libxi6 libxkbcommon0 libgl1`
    * *Fedora:* `sudo dnf install libX11 libXi libxkbcommon mesa-libGL`
    * *Arch:* `sudo pacman -S libx11 libxi libxkbcommon mesa`

### Compilation

```bash
git clone https://github.com/bhyant/42-Gomoku.git
cd 42-Gomoku
make
```

* `make` or `make all`: Compiles the game in release mode.
* `make clean`: Removes the build files.
* `make fclean`: Removes the build files and the executable.
* `make re`: Recompiles the entire project.

### Execution

```bash
./Gomoku
```

### Controls

* `Left click`: Places a stone on the nearest intersection.
* `R`: Starts a new game.

### Testing

The rules and the game flow are covered by unit tests:

```bash
cargo test
```

Every pull request also goes through GitHub Actions, which checks the formatting, the lints, the tests, the build and
that the `Makefile` does not relink.

## Technical Architecture

Each part of the program has a single role:

1. **Board** (`src/board.rs`): Stores the stones and applies the rules of a move: captures, double-threes and
   alignments.
2. **Game** (`src/game.rs`): Runs a match: whose turn it is, the last move, and whether the game is over.
3. **Graphics** (`src/graphics.rs`): Draws the board and the stones with `macroquad`.
4. **Main** (`src/main.rs`): Reads the mouse and keyboard, displays the game information and links everything together.

Two design choices worth noting:

* **The rules know nothing about the interface.** The board can be tested without opening a window, and the AI will be
  able to use it directly.
* **Refused moves are typed errors.** Each reason is a variant of the `MoveError` enum instead of a string, so the
  compiler checks that every case is handled.

## Authors

* **Taj Bhuiyan** ([@bhyant](https://github.com/bhyant)): Endgame captures, double-three rule, draw detection, game
  flow, interface improvements, tests and CI.
* **Alex Yildiz** ([@kazym2k](https://github.com/kazym2k)): Project setup, board, first version of the interface,
  captures and win detection.

## Resources

* [The Rust Programming Language](https://doc.rust-lang.org/book/) – Reference for learning Rust.
* [macroquad](https://docs.rs/macroquad/latest/macroquad/) – Window, drawing and input.
* [Gomoku](https://en.wikipedia.org/wiki/Gomoku) and [Pente](https://en.wikipedia.org/wiki/Pente) – Rules and variants.
* [Minimax](https://en.wikipedia.org/wiki/Minimax) and
  [alpha-beta pruning](https://en.wikipedia.org/wiki/Alpha%E2%80%93beta_pruning) – Basis of the future AI.
