//! The board in the middle: both players' headers and scores, the Roll buttons and dice, the
//! board itself, and the banners laid over it (victory, rescue or truce, "your friend left").

use crate::i18n::{use_i18n, I18n};
use buul_core::bots::Bot;
use buul_core::game::{Event, GameState, Mode, MoveKind, PerPlayer, Player, Winner, COLUMNS, ROWS};
use leptos::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatKind {
    Me,
    Bot,
    Remote,
}

/// Who plays each colour: the person at this screen, a bot, or a friend online.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub kind: SeatKind,
    /// Shown instead of "Player A/B" when known (a nickname or a bot's name).
    pub name: Option<String>,
    pub bot: Option<Bot>,
}

/// A message laid over the board, such as "your friend left", with one action.
#[derive(Clone, Debug, PartialEq)]
pub struct BoardNotice {
    pub title: String,
    pub action: String,
}

fn seat_name(t: &I18n, seats: &PerPlayer<Seat>, p: Player) -> String {
    seats.get(p).name.clone().unwrap_or_else(|| t.f("player", &[p.letter()]))
}

fn event_id(e: Event) -> &'static str {
    match e {
        Event::Rescue => "rescue",
        Event::Truce => "truce",
    }
}

fn status_text(t: &I18n, game: &GameState, p: Player, seats: &PerPlayer<Seat>, locked: bool, selected: bool) -> String {
    let seat = seats.get(p);
    if locked {
        return if seat.kind == SeatKind::Me { t.t("online.waitingStatus") } else { String::new() };
    }
    if let Some(w) = game.winner {
        return match w {
            Winner::Draw => t.t("status.draw"),
            w if w.player() == Some(p) => t.t("status.victory"),
            _ => t.t("status.defeated"),
        };
    }
    if game.turn != p {
        return t.t("status.waiting");
    }
    match seat.kind {
        SeatKind::Bot => t.t("status.thinking"),
        SeatKind::Remote => t.f("online.opponentTurn", &[&seat_name(t, seats, p)]),
        SeatKind::Me => match game.roll {
            None => t.t("status.yourTurn"),
            Some(_) if selected => t.t("status.confirm"),
            Some(r) => t.f("status.pick", &[&r.to_string()]),
        },
    }
}

#[component]
fn PlayerHeader(
    game: Signal<GameState>,
    player: Player,
    seats: Signal<PerPlayer<Seat>>,
    locked: Signal<bool>,
    selected: Signal<bool>,
) -> impl IntoView {
    let t = use_i18n();
    let lower = player.css();
    view! {
        <div class=format!("player-header player-header-{lower}")>
            <div class="player-title">
                <span class=format!("swatch swatch-{lower}") aria-hidden="true"></span>
                <h2>{move || seats.with(|s| seat_name(&t, s, player))}</h2>
                {move || seats.with(|s| {
                    let seat = s.get(player);
                    let online = s.a.kind == SeatKind::Remote || s.b.kind == SeatKind::Remote;
                    let bot = seat.bot.map(|b| {
                        let id = b.personality.id();
                        view! { <span class=format!("bot-tag bot-tag-{id}")>{t.t(&format!("personality.{id}"))}</span> }
                    });
                    let you = (online && seat.kind == SeatKind::Me)
                        .then(|| view! { <span class="bot-tag bot-tag-you">{t.t("online.you")}</span> });
                    (bot, you)
                })}
            </div>
            <p class="player-status">
                {move || seats.with(|s| game.with(|g| status_text(&t, g, player, s, locked.get(), selected.get())))}
            </p>
        </div>
    }
}

/// Race mode scores crowned pieces; capture mode scores captured enemy pieces.
#[component]
fn CrownedBar(game: Signal<GameState>, player: Player) -> impl IntoView {
    let t = use_i18n();
    let race = move || game.with(|g| g.mode == Mode::Race);
    let count = move || game.with(|g| if g.mode == Mode::Race { *g.crowned.get(player) } else { *g.captured.get(player) });
    let label = move || t.t(if race() { "crownedPieces" } else { "capturedPieces" });
    let lower = player.css();
    let other = player.other().css();
    view! {
        <div class=format!("crowned crowned-{lower}")>
            <span class="crowned-label">{label}</span>
            <div class=format!("crowned-bar bg-{lower}") aria-label=move || format!("{}: {}", label(), count())>
                {move || {
                    let race = race();
                    (0..count()).map(|_| if race {
                        view! { <span class="crown-token">"♛"</span> }.into_any()
                    } else {
                        view! { <span class=format!("captured-token bg-{other}")></span> }.into_any()
                    }).collect_view()
                }}
            </div>
        </div>
    }
}

#[component]
fn RollControl(game: Signal<GameState>, player: Player, playable: Signal<bool>, on_roll: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    let lower = player.css();
    let enabled = move || playable.get() && game.with(|g| g.turn == player && g.roll.is_none() && g.winner.is_none());
    let dice = move || game.with(|g| g.dice.get(player).clone());
    view! {
        <div class=format!("roll roll-{lower}")>
            <button
                class=move || format!("roll-button bg-{lower}{}", if enabled() { " roll-button-ready" } else { "" })
                disabled=move || !enabled()
                on:click=move |_| on_roll.run(())
            >
                {move || t.t("roll")}
            </button>
            <div class="dice" aria-label=move || dice().map(|d| d.iter().filter(|x| **x).count().to_string())>
                {move || {
                    dice().unwrap_or_else(|| vec![false; 4]).into_iter().map(|marked| {
                        view! { <span class=format!("die die-{lower}{}", if marked { " die-marked" } else { "" })></span> }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}

/// Clicking a movable piece selects it and marks where it would land; clicking the mark (or the
/// piece again) makes the move.
#[component]
fn Board(
    game: Signal<GameState>,
    playable: Signal<bool>,
    selected_id: RwSignal<Option<String>>,
    on_move: Callback<String>,
) -> impl IntoView {
    let t = use_i18n();
    let preview = Memo::new(move |_| {
        let id = selected_id.get()?;
        game.with(|g| {
            let piece = g.piece(&id)?.clone();
            g.preview_move(&id).map(|p| (piece, p))
        })
    });
    let cell = move |col: i32, row: i32| {
        let letter = COLUMNS[col as usize];
        let shared = move || game.with(|g| g.pieces.iter().filter(|p| p.col == col && p.row == row).count() > 1);
        view! {
            <div class=move || if shared() { "cell cell-shared" } else { "cell" } role="gridcell">
                {(col == 0).then(|| view! { <span class="row-label">{row + 1}</span> })}
                {move || {
                    let selected = selected_id.get();
                    let threatened = preview.with(|p| p.as_ref().and_then(|(_, p)| p.captured_id.clone()));
                    let pieces: Vec<_> = game.with(|g| {
                        g.pieces.iter().filter(|p| p.col == col && p.row == row)
                            .map(|p| (p.clone(), playable.get() && g.can_move(p)))
                            .collect()
                    });
                    pieces.into_iter().map(|(piece, movable)| {
                        let is_selected = selected.as_deref() == Some(piece.id.as_str());
                        let mut class = format!("piece bg-{}", piece.player.css());
                        if movable { class.push_str(" piece-movable"); }
                        if is_selected { class.push_str(" piece-selected"); }
                        if threatened.as_deref() == Some(piece.id.as_str()) { class.push_str(" piece-threatened"); }
                        let label = format!("{}: {letter}{}", t.f("player", &[piece.player.letter()]), row + 1);
                        let id = piece.id.clone();
                        view! {
                            <button class=class disabled=!movable aria-pressed=is_selected.to_string() aria-label=label
                                on:click=move |_| if is_selected { on_move.run(id.clone()) } else { selected_id.set(Some(id.clone())) }
                            ></button>
                        }
                    }).collect_view()
                }}
                {move || preview.get().filter(|(piece, p)| piece.row == row && p.col == col).map(|(piece, p)| {
                    let key = p.effect.map(event_id).unwrap_or(p.kind.id());
                    let title = t.t(&format!("target.{key}"));
                    let icon = match p.kind { MoveKind::Move => "", MoveKind::Capture => "✕", MoveKind::Crown => "♛", MoveKind::Base => "↺" };
                    view! {
                        <button
                            class=format!("target-marker target-{} target-{}", piece.player.css(), p.kind.id())
                            title=title.clone() aria-label=title
                            on:click=move |_| on_move.run(piece.id.clone())
                        >{icon}</button>
                    }
                })}
            </div>
        }
    };
    view! {
        <div class="board" role="grid">
            {(0..COLUMNS.len() as i32).map(|col| view! {
                <div class=if col % 2 == 1 { "column column-dark" } else { "column column-light" } role="row">
                    <span class="column-label">{COLUMNS[col as usize].to_string()}</span>
                    {(0..ROWS).map(|row| cell(col, row)).collect_view()}
                </div>
            }).collect_view()}
        </div>
    }
}

#[component]
fn VictoryBanner(
    game: Signal<GameState>,
    seats: Signal<PerPlayer<Seat>>,
    on_play_again: Callback<()>,
    on_dismiss: Callback<()>,
) -> impl IntoView {
    let t = use_i18n();
    move || {
        let (winner, mode) = game.with(|g| (g.winner, g.mode));
        let winner = winner?;
        let s = seats.get();
        let (title, subtitle, color) = match winner.player() {
            None => (t.t("status.draw"), String::new(), "navy"),
            Some(p) if s.get(p).kind == SeatKind::Me => (t.t("status.victory"), t.t(&format!("result.{}", mode.id())), p.css()),
            Some(p) => (t.t("status.defeated"), t.f("wins", &[&seat_name(&t, &s, p)]), p.css()),
        };
        Some(view! {
            <div class="victory-overlay" role="alertdialog" aria-labelledby="victory-title">
                <div class=format!("victory-card victory-{color}")>
                    <span class="victory-icon" aria-hidden="true">{if mode == Mode::Race { "♛" } else { "⚔" }}</span>
                    <h2 id="victory-title" class="victory-title">{title}</h2>
                    {(!subtitle.is_empty()).then(|| view! { <p class="victory-subtitle">{subtitle}</p> })}
                    <div class="victory-actions">
                        <button class="pill-button victory-primary" on:click=move |_| on_play_again.run(())>{t.t("playAgain")}</button>
                        <button class="pill-button" on:click=move |_| on_dismiss.run(())>{t.t("viewBoard")}</button>
                    </div>
                </div>
            </div>
        })
    }
}

/// Briefly announces a rescue or a truce after the move that caused it.
#[component]
fn EventBanner(game: Signal<GameState>) -> impl IntoView {
    let t = use_i18n();
    let shown = RwSignal::new(None::<(Event, usize)>);
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let trigger = Memo::new(move |_| game.with(|g| (g.event, g.moves.len())));
    Effect::new(move |_| {
        // Keyed by the move, so each announcement is a new element and its animation plays again.
        let (Some(event), key) = trigger.get() else { return };
        shown.set(Some((event, key)));
        if let Some(h) = timer.try_update_value(Option::take).flatten() {
            h.clear();
        }
        timer.set_value(set_timeout_with_handle(move || shown.set(None), Duration::from_millis(2800)).ok());
    });
    move || {
        let kind = event_id(shown.get()?.0);
        Some(view! { <div class=format!("event-banner event-{kind}") role="status">{t.t(&format!("event.{kind}"))}</div> })
    }
}

#[component]
pub fn GameArea(
    game: Signal<GameState>,
    seats: Signal<PerPlayer<Seat>>,
    /// Nothing can be played yet (an online game waiting for the second player).
    locked: Signal<bool>,
    notice: Signal<Option<BoardNotice>>,
    on_notice: Callback<()>,
    on_roll: Callback<()>,
    on_move: Callback<String>,
    on_play_again: Callback<()>,
) -> impl IntoView {
    let selected_id = RwSignal::new(None::<String>);
    let victory_dismissed = RwSignal::new(false);

    // A selection only lasts for the roll it was made with.
    let roll_key = Memo::new(move |_| game.with(|g| (g.turn, g.roll, g.moves.len())));
    Effect::new(move |_| {
        roll_key.track();
        selected_id.set(None);
    });
    let winner = Memo::new(move |_| game.with(|g| g.winner));
    Effect::new(move |_| {
        winner.track();
        victory_dismissed.set(false);
    });

    let on_move = Callback::new(move |id: String| {
        selected_id.set(None);
        on_move.run(id);
    });

    // Only the person at this screen plays, on their own turn.
    let playable = move |p: Player| {
        Signal::derive(move || !locked.get() && notice.with(Option::is_none) && seats.with(|s| s.get(p).kind == SeatKind::Me))
    };
    let selected = Signal::derive(move || selected_id.with(Option::is_some));
    let board_playable = Signal::derive(move || {
        let turn = game.with(|g| g.turn);
        !locked.get() && notice.with(Option::is_none) && seats.with(|s| s.get(turn).kind == SeatKind::Me)
    });

    view! {
        <main class="game-area">
            <div class="game-row game-row-top">
                <PlayerHeader game=game player=Player::A seats=seats locked=locked selected=selected />
                <CrownedBar game=game player=Player::A />
            </div>
            <div class="game-row game-row-board">
                <RollControl game=game player=Player::A playable=playable(Player::A) on_roll=on_roll />
                <Board game=game playable=board_playable selected_id=selected_id on_move=on_move />
                <RollControl game=game player=Player::B playable=playable(Player::B) on_roll=on_roll />
                <EventBanner game=game />
                {move || match notice.get() {
                    Some(n) => view! {
                        <div class="victory-overlay" role="alertdialog" aria-labelledby="notice-title">
                            <div class="victory-card notice-card">
                                <h2 id="notice-title" class="notice-title">{n.title}</h2>
                                <div class="victory-actions">
                                    <button class="pill-button victory-primary" on:click=move |_| on_notice.run(())>{n.action}</button>
                                </div>
                            </div>
                        </div>
                    }.into_any(),
                    None => (!victory_dismissed.get()).then(|| view! {
                        <VictoryBanner game=game seats=seats on_play_again=on_play_again
                            on_dismiss=Callback::new(move |_: ()| victory_dismissed.set(true)) />
                    }).into_any(),
                }}
            </div>
            <div class="game-row game-row-bottom">
                <CrownedBar game=game player=Player::B />
                <PlayerHeader game=game player=Player::B seats=seats locked=locked selected=selected />
            </div>
        </main>
    }
}
