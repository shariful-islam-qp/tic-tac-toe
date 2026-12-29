//! Settings and scores, saved in the browser between visits.

use leptos::prelude::window;
use serde::{Deserialize, Serialize};

use crate::game::{Difficulty, Outcome, Player};

const STORAGE_KEY: &str = "tictactoe";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Computer,
    Friend,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scores {
    #[serde(rename = "X")]
    pub x: u32,
    #[serde(rename = "O")]
    pub o: u32,
    pub draw: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct ScoresByMode {
    computer: Scores,
    friend: Scores,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub difficulty: Difficulty,
    scores: ScoresByMode,
}

impl Settings {
    /// Scores for the selected mode.
    pub fn scores(&self) -> Scores {
        match self.mode {
            Mode::Computer => self.scores.computer,
            Mode::Friend => self.scores.friend,
        }
    }

    fn scores_mut(&mut self) -> &mut Scores {
        match self.mode {
            Mode::Computer => &mut self.scores.computer,
            Mode::Friend => &mut self.scores.friend,
        }
    }

    pub fn record(&mut self, outcome: Outcome) {
        let scores = self.scores_mut();
        match outcome {
            Outcome::Win {
                player: Player::X, ..
            } => scores.x += 1,
            Outcome::Win {
                player: Player::O, ..
            } => scores.o += 1,
            Outcome::Draw => scores.draw += 1,
        }
    }

    pub fn reset_scores(&mut self) {
        *self.scores_mut() = Scores::default();
    }

    /// Falls back to the defaults if storage is blocked, empty or corrupted.
    pub fn load() -> Self {
        storage()
            .and_then(|storage| storage.get_item(STORAGE_KEY).ok()?)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    /// Storage can be unavailable in private browsing; the game still works without it.
    pub fn save(&self) {
        if let (Some(storage), Ok(json)) = (storage(), serde_json::to_string(self)) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_settings_saved_by_the_javascript_version() {
        let json = r#"{"mode":"friend","difficulty":"hard","scores":{"computer":{"X":1,"O":2,"draw":3},"friend":{"X":4,"O":5,"draw":6}}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.mode, Mode::Friend);
        assert_eq!(settings.difficulty, Difficulty::Hard);
        assert_eq!(
            settings.scores(),
            Scores {
                x: 4,
                o: 5,
                draw: 6
            }
        );
        assert_eq!(serde_json::to_string(&settings).unwrap(), json);
    }

    #[test]
    fn keeps_separate_scores_for_each_mode() {
        let mut settings = Settings::default();
        settings.record(Outcome::Draw);
        settings.mode = Mode::Friend;
        assert_eq!(settings.scores(), Scores::default());
        settings.record(Outcome::Draw);
        settings.reset_scores();
        settings.mode = Mode::Computer;
        assert_eq!(settings.scores().draw, 1);
    }
}
