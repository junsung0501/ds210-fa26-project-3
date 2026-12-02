//! Your agent. Checkpoint 2 is the search; checkpoint 3 is the heuristic.

use std::time::Duration;

use crate::agent::Agent;
use crate::board::{Board, Cell, Position};
use crate::player::Player;

/// The type of a heuristic: any function that looks at a board and returns a score from
/// X's point of view. `score_only` and `my_heuristic` below both have this type.
pub type Heuristic = fn(&Board) -> i32;

/// What your agent is called in standings. Change this when you enter the tournament:
/// letters, digits and underscores only, up to 20 characters.
pub const AGENT_NAME: &str = "OpenTwos";

pub struct Minimax {
    /// How many moves ahead to look. `usize::MAX` means all the way to the end.
    max_depth: usize,
    /// What this agent calls itself in standings.
    label: String,
    /// How to guess at a position it didn't finish searching.
    heuristic: Heuristic,
}

impl Minimax {
    /// Searches every line of play to the end of the game. Fine on 3x3, hopeless on 5x5.
    pub fn new() -> Minimax {
        Minimax { max_depth: usize::MAX, label: String::from(AGENT_NAME), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with `my_heuristic`. Depth 1 looks at each
    /// legal move and nothing further, which with `score_only` is exactly what `Greedy` does.
    pub fn with_depth(depth: usize) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{AGENT_NAME}(depth {depth})"), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with the function you pass. Give it a
    /// name, so you can tell two versions apart in the standings.
    ///
    /// ```ignore
    /// let agent = Minimax::with_heuristic(4, "score only", score_only);
    /// ```
    pub fn with_heuristic(depth: usize, label: &str, heuristic: Heuristic) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{label}(depth {depth})"), heuristic }
    }

    /// The best score the player to move can force from `board`, looking `depth` moves
    /// ahead. Scores are from X's point of view: X picks the biggest, O the smallest.
        fn search(&self, board: &mut Board, depth: usize) -> i32 {
        // Checkpoint 2. The recursive part.
        //   1. If the game is over, the score is `board.score()`. Nothing to search.
        //   2. If `depth` is 0, you have looked as far as you're allowed. Return the
        //      agent's guess: `(self.heuristic)(board)`. The parentheses around
        //      `self.heuristic` say "the function stored in this field", and the second
        //      pair calls it.
        //   3. Otherwise, for every legal move: apply it, call `search` on the result with
        //      one less depth, and undo it. X keeps the biggest score it sees, O the
        //      smallest. That is the whole algorithm.
        // `board.to_move()` tells you whose turn it is at this point in the search.
        if board.is_over() {
            return board.score();
        }
        if depth == 0 {
            return (self.heuristic)(board);
        }

        let maximizing = board.to_move() == Player::X;
        let mut best = if maximizing { i32::MIN } else { i32::MAX };

        for position in board.moves() {
            board.apply_move(position);
            let score = self.search(board, depth - 1);
            board.undo();

            if maximizing {
                if score > best {
                    best = score;
                }
            } else if score < best {
                best = score;
            }
        }
        best
    }
}

impl Agent for Minimax {
    fn name(&self) -> String {
        self.label.clone()
    }

    fn choose_move(&self, board: &Board, _time_limit: Duration) -> Position {
        // Checkpoint 2. Same loop as `search`, except you keep the move, not just the score.
        // `board` is borrowed, so clone it first to have one you can apply moves to.
        // Applying a move here is the first level of the search, so call `search` with
        // `self.max_depth - 1`. The constructors make sure `max_depth` is at least 1.
        let mut board = board.clone();
        let maximizing = board.to_move() == Player::X;
        let mut best_score = if maximizing { i32::MIN } else { i32::MAX };
        let mut best_move = board.moves()[0];

        for position in board.moves() {
            board.apply_move(position);
            let score = self.search(&mut board, self.max_depth - 1);
            board.undo();

            if (maximizing && score > best_score) || (!maximizing && score < best_score) {
                best_score = score;
                best_move = position;
            }
        }
        best_move
    }
}

/// The simplest heuristic: who is ahead right now. Ours, kept so you have something to
/// measure yours against.
pub fn score_only(board: &Board) -> i32 {
    board.score()
}

/// Counts "open twos": three cells in a line where two hold the same player's mark and the
/// third is empty, so that player is one move from a run of three. A wall or the other
/// player's mark in the line kills it. Returns (X's open twos, O's open twos).
fn open_twos(board: &Board) -> (i32, i32) {
    let n = board.size() as isize;
    let directions: [(isize, isize); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];
    let mut x_twos = 0;
    let mut o_twos = 0;
    for row in 0..n {
        for col in 0..n {
            for (dr, dc) in directions {
                let end_row = row + 2 * dr;
                let end_col = col + 2 * dc;
                if end_row < 0 || end_row >= n || end_col < 0 || end_col >= n {
                    continue;
                }
                let window = [
                    board.cell(row as usize, col as usize),
                    board.cell((row + dr) as usize, (col + dc) as usize),
                    board.cell(end_row as usize, end_col as usize),
                ];
                let xs = window.iter().filter(|c| **c == Cell::X).count();
                let os = window.iter().filter(|c| **c == Cell::O).count();
                let empties = window.iter().filter(|c| **c == Cell::Empty).count();
                if xs == 2 && empties == 1 {
                    x_twos += 1;
                }
                if os == 2 && empties == 1 {
                    o_twos += 1;
                }
            }
        }
    }
    (x_twos, o_twos)
}

/// Your heuristic: a guess at how the game will end from a position that isn't finished.
/// Positive favors X, negative favors O. A finished run counts 2, and an open two counts 1,
/// because it is one move from a run but can still be blocked.
pub fn my_heuristic(board: &Board) -> i32 {
    let (x_twos, o_twos) = open_twos(board);
    2 * board.score() + x_twos - o_twos
}
