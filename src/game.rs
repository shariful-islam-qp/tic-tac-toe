//! Pure game rules and computer player. No browser access, so `cargo test` covers it.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    X,
    O,
}

impl Player {
    pub fn other(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Player::X => "X",
            Player::O => "O",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Difficulty {
    /// Chance that the computer plays an optimal move instead of a random one.
    fn skill(self) -> f64 {
        match self {
            Difficulty::Easy => 0.1,
            Difficulty::Medium => 0.65,
            Difficulty::Hard => 1.0,
        }
    }
}

pub type Board = [Option<Player>; 9];
pub type Line = [usize; 3];

const LINES: [Line; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win { player: Player, line: Line },
    Draw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round {
    pub board: Board,
    pub starter: Player,
    pub turn: Player,
}

impl Round {
    pub fn new(starter: Player) -> Self {
        Self {
            board: [None; 9],
            starter,
            turn: starter,
        }
    }

    /// Plays the current player's move. Returns false if it isn't allowed.
    pub fn play(&mut self, index: usize) -> bool {
        if self.board[index].is_some() || self.outcome().is_some() {
            return false;
        }
        self.board[index] = Some(self.turn);
        self.turn = self.turn.other();
        true
    }

    /// The result of the round, or None while it is still being played.
    pub fn outcome(&self) -> Option<Outcome> {
        find_win(&self.board).or_else(|| {
            self.board
                .iter()
                .all(Option::is_some)
                .then_some(Outcome::Draw)
        })
    }
}

fn find_win(board: &Board) -> Option<Outcome> {
    LINES.into_iter().find_map(|line| {
        let [a, b, c] = line.map(|i| board[i]);
        let player = a?;
        (a == b && a == c).then_some(Outcome::Win { player, line })
    })
}

fn free_cells(board: &Board) -> impl Iterator<Item = usize> + '_ {
    (0..board.len()).filter(|&i| board[i].is_none())
}

fn with_move(board: &Board, index: usize, player: Player) -> Board {
    let mut next = *board;
    next[index] = Some(player);
    next
}

/// Best achievable score for `player`, who is about to move. Faster wins score higher.
fn score(board: &Board, player: Player) -> i32 {
    if find_win(board).is_some() {
        // The opponent just completed a line.
        return -(free_cells(board).count() as i32 + 1);
    }
    free_cells(board)
        .map(|i| -score(&with_move(board, i, player), player.other()))
        .max()
        .unwrap_or(0)
}

/// All moves that are equally optimal for `player`.
fn best_moves(board: &Board, player: Player) -> Vec<usize> {
    let rated: Vec<(usize, i32)> = free_cells(board)
        .map(|i| (i, -score(&with_move(board, i, player), player.other())))
        .collect();
    let top = rated.iter().map(|&(_, value)| value).max();
    rated
        .into_iter()
        .filter(|&(_, value)| Some(value) == top)
        .map(|(index, _)| index)
        .collect()
}

/// Picks a move, or None if the board is full. `random` must return values in 0..1.
pub fn choose_move(
    board: &Board,
    player: Player,
    difficulty: Difficulty,
    mut random: impl FnMut() -> f64,
) -> Option<usize> {
    let options = if random() < difficulty.skill() {
        best_moves(board, player)
    } else {
        free_cells(board).collect()
    };
    options
        .get((random() * options.len() as f64) as usize)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Board {
        let cells: Vec<_> = text
            .chars()
            .map(|c| match c {
                'X' => Some(Player::X),
                'O' => Some(Player::O),
                _ => None,
            })
            .collect();
        cells.try_into().expect("a board has 9 cells")
    }

    #[test]
    fn detects_a_win_on_every_line_for_both_players() {
        for player in [Player::X, Player::O] {
            for line in LINES {
                let mut round = Round::new(Player::X);
                for index in line {
                    round.board[index] = Some(player);
                }
                assert_eq!(round.outcome(), Some(Outcome::Win { player, line }));
            }
        }
    }

    #[test]
    fn recognises_a_draw() {
        let mut round = Round::new(Player::X);
        round.board = parse("XOXXOOOXX");
        assert_eq!(round.outcome(), Some(Outcome::Draw));
    }

    #[test]
    fn rejects_taken_cells_and_moves_after_the_end() {
        let mut round = Round::new(Player::X);
        assert!(round.play(0));
        assert!(!round.play(0));
        assert_eq!(round.turn, Player::O);
        for index in [3, 1, 4, 2] {
            assert!(round.play(index));
        }
        assert!(!round.play(8));
    }

    #[test]
    fn takes_a_win_and_prefers_it_over_blocking() {
        assert_eq!(best_moves(&parse("XX-OO----"), Player::O), [5]);
    }

    #[test]
    fn blocks_an_immediate_threat() {
        assert_eq!(best_moves(&parse("XX--O----"), Player::O), [2]);
    }

    #[test]
    fn every_difficulty_only_picks_free_cells() {
        let board = parse("XOX-O-X-O");
        for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            for first in 0..100 {
                for second in 0..100 {
                    let mut values = [first, second].into_iter().map(|n| f64::from(n) / 100.0);
                    let index = choose_move(&board, Player::X, difficulty, || {
                        values.next().expect("two random values are enough")
                    });
                    assert!(board[index.expect("the board has free cells")].is_none());
                }
            }
        }
    }

    #[test]
    fn hard_never_loses_whatever_the_human_plays_and_whoever_starts() {
        fn explore(round: Round) {
            match round.outcome() {
                Some(Outcome::Win { player, .. }) => assert_eq!(player, Player::O),
                Some(Outcome::Draw) => {}
                None => {
                    let moves = match round.turn {
                        Player::O => best_moves(&round.board, Player::O),
                        Player::X => free_cells(&round.board).collect(),
                    };
                    for index in moves {
                        let mut next = round;
                        assert!(next.play(index));
                        explore(next);
                    }
                }
            }
        }
        explore(Round::new(Player::X));
        explore(Round::new(Player::O));
    }
}
