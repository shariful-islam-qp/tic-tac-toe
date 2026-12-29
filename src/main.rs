mod browser;
mod game;
mod settings;

use std::time::Duration;

use game::{Difficulty, Outcome, Player, Round, choose_move};
use leptos::{ev, prelude::*};
use settings::{Mode, Settings};

const HUMAN: Player = Player::X;
const COMPUTER: Player = Player::O;
const COMPUTER_DELAY: Duration = Duration::from_millis(450);

fn main() {
    browser::register_service_worker();
    mount_to_body(App);
}

/// Everything that changes while playing, and the actions that change it.
#[derive(Clone, Copy)]
struct Game {
    settings: RwSignal<Settings>,
    round: RwSignal<Round>,
    computer_timer: StoredValue<Option<TimeoutHandle>>,
}

impl Game {
    fn new() -> Self {
        Self {
            settings: RwSignal::new(Settings::load()),
            round: RwSignal::new(Round::new(HUMAN)),
            computer_timer: StoredValue::new(None),
        }
    }

    fn mode(self) -> Mode {
        self.settings.with(|s| s.mode)
    }

    fn vs_computer(self) -> bool {
        self.mode() == Mode::Computer
    }

    fn outcome(self) -> Option<Outcome> {
        self.round.with(Round::outcome)
    }

    fn is_computers_turn(self) -> bool {
        let round = self.round.get_untracked();
        self.settings.with_untracked(|s| s.mode) == Mode::Computer
            && round.turn == COMPUTER
            && round.outcome().is_none()
    }

    fn start_round(self, starter: Player) {
        if let Some(timer) = self.computer_timer.get_value() {
            timer.clear();
        }
        self.round.set(Round::new(starter));
        self.queue_computer_move();
    }

    /// Restarts the round, or starts the next one if it has finished.
    fn next_round(self) {
        let round = self.round.get_untracked();
        // Alternate who goes first after a finished round, to keep things fair.
        self.start_round(match round.outcome() {
            Some(_) => round.starter.other(),
            None => round.starter,
        });
    }

    fn change_settings(self, change: impl FnOnce(&mut Settings)) {
        self.settings.update(change);
        self.start_round(HUMAN);
    }

    fn tap(self, index: usize) {
        if !self.is_computers_turn() {
            self.play(index);
        }
    }

    fn play(self, index: usize) {
        let mut round = self.round.get_untracked();
        if !round.play(index) {
            return;
        }
        self.round.set(round);
        match round.outcome() {
            Some(outcome) => {
                self.settings.update(|s| s.record(outcome));
                browser::vibrate(80);
            }
            None => browser::vibrate(12),
        }
        self.queue_computer_move();
    }

    fn queue_computer_move(self) {
        if !self.is_computers_turn() {
            return;
        }
        let play = move || {
            let board = self.round.get_untracked().board;
            let difficulty = self.settings.with_untracked(|s| s.difficulty);
            if let Some(index) = choose_move(&board, COMPUTER, difficulty, js_sys::Math::random) {
                self.play(index);
            }
        };
        self.computer_timer
            .set_value(set_timeout_with_handle(play, COMPUTER_DELAY).ok());
    }

    fn status(self) -> &'static str {
        let turn = self.round.with(|r| r.turn);
        match (self.mode(), self.outcome()) {
            (_, Some(Outcome::Draw)) => "It's a draw!",
            (Mode::Computer, Some(Outcome::Win { player: HUMAN, .. })) => "You win!",
            (Mode::Computer, Some(Outcome::Win { .. })) => "Computer wins!",
            (Mode::Friend, Some(Outcome::Win { player, .. })) => match player {
                Player::X => "X wins!",
                Player::O => "O wins!",
            },
            (Mode::Computer, None) if turn == HUMAN => "Your turn",
            (Mode::Computer, None) => "Computer is thinking…",
            (Mode::Friend, None) => match turn {
                Player::X => "X's turn",
                Player::O => "O's turn",
            },
        }
    }

    /// The player the status is about, which sets its colour.
    fn status_player(self) -> Option<&'static str> {
        match self.outcome() {
            Some(Outcome::Win { player, .. }) => Some(player.as_str()),
            Some(Outcome::Draw) => None,
            None => Some(self.round.with(|r| r.turn.as_str())),
        }
    }
}

#[component]
fn App() -> impl IntoView {
    let game = Game::new();
    Effect::new(move || game.settings.with(Settings::save));

    let can_install = RwSignal::new(browser::can_install());
    window_event_listener(
        ev::Custom::<web_sys::Event>::new("installchange"),
        move |_| {
            can_install.set(browser::can_install());
        },
    );

    view! {
        <main>
            <h1>"Tic Tac Toe"</h1>

            <Picker
                name="mode"
                legend="Opponent"
                options=&[(Mode::Computer, "vs Computer"), (Mode::Friend, "2 Players")]
                selected=move || game.mode()
                on_select=move |mode| game.change_settings(|s| s.mode = mode)
            />
            <Show when=move || game.vs_computer()>
                <Picker
                    name="difficulty"
                    legend="Difficulty"
                    options=&[
                        (Difficulty::Easy, "Easy"),
                        (Difficulty::Medium, "Medium"),
                        (Difficulty::Hard, "Hard"),
                    ]
                    selected=move || game.settings.with(|s| s.difficulty)
                    on_select=move |difficulty| {
                        game.change_settings(|s| s.difficulty = difficulty)
                    }
                />
            </Show>

            <ScoreBoard game/>

            <p id="status" role="status" data-player=move || game.status_player()>
                {move || game.status()}
            </p>

            <div
                id="board"
                role="group"
                aria-label="Game board"
                class:over=move || game.outcome().is_some()
            >
                {(0..9).map(|index| view! { <Cell game index/> }).collect_view()}
            </div>

            <div class="actions">
                <button type="button" class="primary" on:click=move |_| game.next_round()>
                    {move || if game.outcome().is_some() { "Play again" } else { "Restart round" }}
                </button>
                <button
                    type="button"
                    on:click=move |_| game.settings.update(Settings::reset_scores)
                >
                    "Reset scores"
                </button>
            </div>

            <Show when=move || can_install.get()>
                <button type="button" on:click=|_| browser::show_install_prompt()>
                    "Install app"
                </button>
            </Show>
            {browser::needs_ios_install_hint().then(|| view! {
                <p id="ios-hint">
                    "To install: tap " <strong>"Share"</strong> ", then "
                    <strong>"Add to Home Screen"</strong> "."
                </p>
            })}
        </main>
    }
}

/// A row of radio buttons styled as a segmented control.
#[component]
fn Picker<T, S, F>(
    name: &'static str,
    legend: &'static str,
    options: &'static [(T, &'static str)],
    selected: S,
    on_select: F,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
    S: Fn() -> T + Copy + Send + Sync + 'static,
    F: Fn(T) + Copy + Send + Sync + 'static,
{
    let choices = options.iter().map(|&(value, label)| {
        view! {
            <label>
                <input
                    type="radio"
                    name=name
                    prop:checked=move || selected() == value
                    on:change=move |_| on_select(value)
                />
                <span>{label}</span>
            </label>
        }
    });
    view! {
        <fieldset class="segmented">
            <legend>{legend}</legend>
            {choices.collect_view()}
        </fieldset>
    }
}

#[component]
fn ScoreBoard(game: Game) -> impl IntoView {
    let scores = move || game.settings.with(Settings::scores);
    view! {
        <dl class="scores">
            <div class="x">
                <dt>{move || if game.vs_computer() { "You (X)" } else { "Player X" }}</dt>
                <dd>{move || scores().x}</dd>
            </div>
            <div>
                <dt>"Draws"</dt>
                <dd>{move || scores().draw}</dd>
            </div>
            <div class="o">
                <dt>{move || if game.vs_computer() { "Computer (O)" } else { "Player O" }}</dt>
                <dd>{move || scores().o}</dd>
            </div>
        </dl>
    }
}

#[component]
fn Cell(game: Game, index: usize) -> impl IntoView {
    // A memo, so a mark is only drawn (and animated) when this cell changes.
    let mark = Memo::new(move |_| game.round.with(|r| r.board[index]));
    let is_winning =
        move || matches!(game.outcome(), Some(Outcome::Win { line, .. }) if line.contains(&index));
    let label = move || {
        let content = mark.get().map_or("empty", Player::as_str);
        format!("Row {}, column {}, {content}", index / 3 + 1, index % 3 + 1)
    };
    let is_disabled = move || mark.get().is_some() || game.outcome().is_some();

    view! {
        <button
            type="button"
            class="cell"
            class:win=is_winning
            aria-label=label
            aria-disabled=move || is_disabled().to_string()
            on:click=move |_| game.tap(index)
        >
            {move || mark.get().map(|player| view! { <Mark player/> })}
        </button>
    }
}

#[component]
fn Mark(player: Player) -> impl IntoView {
    match player {
        Player::X => view! {
            <svg viewBox="0 0 100 100" class="mark x" aria-hidden="true">
                <path pathLength="1" d="M24 24 76 76"/>
                <path pathLength="1" d="M76 24 24 76"/>
            </svg>
        }
        .into_any(),
        Player::O => view! {
            <svg viewBox="0 0 100 100" class="mark o" aria-hidden="true">
                <circle pathLength="1" cx="50" cy="50" r="28"/>
            </svg>
        }
        .into_any(),
    }
}
