//! Buul in the browser: the whole interface, written with Leptos and compiled to WebAssembly.
//! The rules, bots and colours come from `buul-core`; Firebase (accounts and online games) goes
//! through the small JavaScript bridge in js/bridge.js.

mod account;
mod bridge;
mod components;
mod i18n;
mod online;
mod store;

use account::Account;
use buul_core::bots::{pick_bot, BOTS, Bot, choose_move};
use buul_core::colors::{color_variables, resolve_colors, PIECE_COLORS};
use buul_core::game::{throw_dice, GameState, Mode, PerPlayer, Player};
use components::game_area::{BoardNotice, GameArea, Seat, SeatKind};
use components::history::MoveHistory;
use components::modals::{InfoModal, LearnModal, PrivacyModal, SettingsModal};
use components::account_modal::AccountModal;
use components::online_modal::{OnlineIntent, OnlineModal};
use components::sidebar::{LeftSidebar, MobileBar};
use i18n::{I18n, Lang};
use leptos::prelude::*;
use online::{format_code, Online};
use std::time::Duration;
use wasm_bindgen::prelude::*;

/// The layout is designed at this size and scaled to fit the window, so it looks the same at any
/// resolution or browser zoom.
const STAGE_WIDTH: f64 = 1400.0;
const STAGE_HEIGHT: f64 = 760.0;
const BOT_DELAY_MS: u64 = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    Learn,
    Settings,
    Account,
    About,
    Privacy,
    Online,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponent {
    Bot,
    Online,
}

#[derive(Clone, Debug)]
enum Action {
    Roll(Vec<bool>),
    Move(String),
    New(Mode),
}

fn reduce(state: &GameState, action: &Action) -> GameState {
    match action {
        Action::Roll(dice) => state.apply_roll(dice),
        Action::Move(id) => state.move_piece(id),
        Action::New(mode) => GameState::new(*mode),
    }
}

fn make_game_id() -> String {
    let n = format!("{:06}", (store::random() * 1_000_000.0) as u32);
    format!("{}-{}", &n[..3], &n[3..])
}

/// Upright screens narrower than a desktop (phones, tablets held vertically) get the phone layout;
/// everything else gets the desktop stage, scaled to fit.
fn measure_viewport() -> (bool, f64) {
    let w = window();
    let width = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(STAGE_WIDTH);
    let height = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(STAGE_HEIGHT);
    (height > width && width < 1000.0, (width / STAGE_WIDTH).min(height / STAGE_HEIGHT))
}

fn random_bot(choice: &str) -> Bot {
    pick_bot(choice, &mut store::random)
}

/// A setting remembered in this browser.
fn stored(key: &'static str, fallback: &str, allowed: &[&str]) -> RwSignal<String> {
    let signal = RwSignal::new(store::setting(key, fallback, allowed));
    Effect::new(move |_| store::set(key, &signal.get()));
    signal
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook_lite();
    leptos::mount::mount_to_body(App);
}

/// Shows Rust panics in the browser console instead of an "unreachable" error.
fn console_error_panic_hook_lite() {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
}

#[component]
fn App() -> impl IntoView {
    let lang_id = store::setting("buul.lang", "en", &["en", "es"]);
    let i18n = I18n { lang: RwSignal::new(Lang::from_id(&lang_id).unwrap_or(Lang::En)) };
    provide_context(i18n);
    Effect::new(move |_| {
        let lang = i18n.lang.get().id();
        store::set("buul.lang", lang);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", lang);
        }
    });

    let bot_ids: Vec<&str> = std::iter::once("random").chain(BOTS.iter().map(|b| b.id)).collect();
    let bot_choice = stored("buul.bot", "random", &bot_ids);
    let sound = stored("buul.sound", "on", &["on", "off"]);
    let color_ids: Vec<&str> = PIECE_COLORS.iter().map(|c| c.id).collect();
    let my_color = stored("buul.color", "turquoise", &color_ids);
    // Light until the player picks dark; the choice is shared by every Mati Mati project
    // (theme/mati-theme.js keeps it and sets it before the page draws).
    let theme_now = document().document_element().and_then(|r| r.get_attribute("data-theme"));
    let theme = RwSignal::new(theme_now.unwrap_or_else(|| "light".into()));
    let toggle_theme = Callback::new(move |_: ()| theme.set(bridge::toggle_theme()));

    let bot = RwSignal::new(random_bot(&bot_choice.get_untracked()));
    let local_game = RwSignal::new(GameState::new(Mode::Race));
    let game_id = RwSignal::new(make_game_id());
    let modal = RwSignal::new(None::<ModalKind>);
    let online_intent = RwSignal::new(OnlineIntent::Create(Mode::Race));
    let viewport = RwSignal::new(measure_viewport());
    // Fires on window resizes, rotation and browser zoom alike.
    let _ = window_event_listener(leptos::ev::resize, move |_| viewport.set(measure_viewport()));
    let menu_open = RwSignal::new(false);

    let account = Account::new();
    provide_context(account);
    let online = Online::new(account.uid.into());
    provide_context(online);

    let in_online = Memo::new(move |_| online.session.with(Option::is_some));
    let my_side = Memo::new(move |_| online.session.with(|s| s.as_ref().map(|s| s.side)));
    let online_status = Memo::new(move |_| online.game.with(|g| g.as_ref().map(|g| g.status.clone())));

    // While an online game is loading, an empty board stands in for it.
    let game = Memo::new(move |_| {
        if in_online.get() {
            online.game.with(|g| g.as_ref().map(|g| g.state.clone())).unwrap_or_else(|| GameState::new(Mode::Race))
        } else {
            local_game.get()
        }
    });
    let locked = Signal::derive(move || in_online.get() && online_status.get().as_deref() != Some("playing"));

    let seats = Memo::new(move |_| {
        if in_online.get() {
            let side = my_side.get();
            let name = |p: Player| online.game.with(|g| g.as_ref().and_then(|g| g.players.get(p)).map(|p| p.nickname.clone()));
            let kind = |p: Player| if side == Some(p) { SeatKind::Me } else { SeatKind::Remote };
            PerPlayer {
                a: Seat { kind: kind(Player::A), name: name(Player::A), bot: None },
                b: Seat { kind: kind(Player::B), name: name(Player::B), bot: None },
            }
        } else {
            let b = bot.get();
            PerPlayer {
                a: Seat { kind: SeatKind::Me, name: account.profile.with(|p| p.as_ref().map(|p| p.nickname.clone())), bot: None },
                b: Seat { kind: SeatKind::Bot, name: Some(b.name.to_string()), bot: Some(b) },
            }
        }
    });

    // Against a bot you play A and the bot keeps orange unless you picked it.
    let colors = Memo::new(move |_| {
        let mine = my_color.get();
        match my_side.get() {
            Some(side) => {
                let theirs = online.game.with(|g| g.as_ref().and_then(|g| g.players.get(side.other())).and_then(|p| p.color.clone()));
                resolve_colors(&mine, side, theirs.as_deref())
            }
            None => resolve_colors(&mine, Player::A, None),
        }
    });

    // Plays "message sent" when the turn passes to the person at this screen and "message
    // received" when it passes to their opponent.
    let turn = Memo::new(move |_| game.with(|g| g.turn));
    let first_turn = StoredValue::new(true);
    let sounds = StoredValue::new_local((
        web_sys::HtmlAudioElement::new_with_src("assets/sounds/message-sent.wav").ok(),
        web_sys::HtmlAudioElement::new_with_src("assets/sounds/message-receive.wav").ok(),
    ));
    Effect::new(move |_| {
        let turn = turn.get();
        if first_turn.get_value() {
            first_turn.set_value(false);
            return;
        }
        if sound.get_untracked() != "on" || game.with_untracked(|g| g.winner.is_some()) {
            return;
        }
        let mine = seats.with_untracked(|s| s.get(turn).kind == SeatKind::Me);
        sounds.with_value(|(sent, received)| {
            if let Some(audio) = if mine { sent } else { received } {
                audio.set_current_time(0.0);
                // Browsers may block sound until the page has been clicked; that's fine to ignore.
                let _ = audio.play();
            }
        });
    });

    // An invite link (?join=123456) opens the join popup with the code filled in.
    let params = store::search_params();
    if let Some(code) = params.get("join") {
        params.delete("join");
        let rest = params.to_string().as_string().unwrap_or_default();
        let loc = window().location();
        let url = loc.pathname().unwrap_or_default() + &if rest.is_empty() { String::new() } else { format!("?{rest}") };
        let _ = window().history().map(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(&url)));
        online_intent.set(OnlineIntent::Join(Some(code)));
        modal.set(Some(ModalKind::Online));
    }
    let debug = store::search_params().has("debug");

    // The online popup closes by itself once the friend has joined.
    Effect::new(move |_| {
        if online_status.get().as_deref() == Some("playing") && modal.get_untracked() == Some(ModalKind::Online) {
            modal.set(None);
        }
    });

    // A signed-in player's statistics count games against bots, where they always play A.
    let winner = Memo::new(move |_| game.with(|g| g.winner));
    Effect::new(move |_| {
        if let Some(w) = winner.get() {
            if !in_online.get_untracked() {
                account.record_game(game.with_untracked(|g| g.mode), w.player() == Some(Player::A));
            }
        }
    });

    // The bot always plays B: it rolls, then picks a piece according to its personality.
    let bot_timer = StoredValue::new_local(None::<TimeoutHandle>);
    Effect::new(move |_| {
        let state = game.get();
        let b = bot.get();
        if let Some(t) = bot_timer.try_update_value(Option::take).flatten() {
            t.clear();
        }
        if in_online.get() || state.turn != Player::B || state.winner.is_some() {
            return;
        }
        let handle = set_timeout_with_handle(
            move || {
                if state.roll.is_none() {
                    local_game.set(state.apply_roll(&throw_dice(&mut store::random)));
                } else if let Some(id) = choose_move(&state, b.personality, &mut store::random) {
                    local_game.set(state.move_piece(&id));
                }
            },
            Duration::from_millis(BOT_DELAY_MS),
        );
        bot_timer.set_value(handle.ok());
    });

    // Online, a move is worked out here and saved for both players; against a bot it stays local.
    let act = move |action: Action| {
        if !in_online.get_untracked() {
            local_game.update(|g| *g = reduce(g, &action));
            return;
        }
        let Some(current) = online.game.get_untracked() else { return };
        if current.status != "playing" {
            return;
        }
        let next = reduce(&current.state, &action);
        if next != current.state {
            online.save_state(next);
        }
    };

    let start_bot_game = move |mode: Mode| {
        if in_online.get_untracked() {
            online.leave_now();
        }
        bot.set(random_bot(&bot_choice.get_untracked()));
        game_id.set(make_game_id());
        local_game.set(GameState::new(mode));
    };

    let start_game = Callback::new(move |(opponent, mode): (Opponent, Mode)| {
        menu_open.set(false);
        match opponent {
            Opponent::Bot => start_bot_game(mode),
            Opponent::Online => {
                online_intent.set(OnlineIntent::Create(mode));
                modal.set(Some(ModalKind::Online));
            }
        }
    });
    let on_join = Callback::new(move |_: ()| {
        menu_open.set(false);
        online_intent.set(OnlineIntent::Join(None));
        modal.set(Some(ModalKind::Online));
    });
    let open = Callback::new(move |kind: ModalKind| {
        menu_open.set(false);
        modal.set(Some(kind));
    });

    // A specific bot takes over the current game right away; "random" applies from the next game.
    let change_bot_choice = Callback::new(move |choice: String| {
        if choice != "random" {
            bot.set(random_bot(&choice));
        }
        bot_choice.set(choice);
    });

    let close = Callback::new(move |_: ()| modal.set(None));
    let _ = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() == "Escape" {
            modal.set(None);
        }
    });

    let notice = Memo::new(move |_| {
        let side = my_side.get()?;
        let (status, left_by) = online.game.with(|g| g.as_ref().map(|g| (g.status.clone(), g.left_by)))?;
        if status != "left" || left_by == Some(side) {
            return None;
        }
        let other = side.other();
        let name = seats.with(|s| s.get(other).name.clone()).unwrap_or_else(|| i18n.f("player", &[other.letter()]));
        Some(BoardNotice { title: i18n.f("online.left", &[&name]), action: i18n.t("online.backToBots") })
    });

    let opponent = Signal::derive(move || if in_online.get() { Opponent::Online } else { Opponent::Bot });
    let mode = Signal::derive(move || game.with(|g| g.mode));
    let sidebar = move || {
        view! {
            <LeftSidebar opponent=opponent mode=mode on_start=start_game on_join=on_join on_open=open
                theme=theme.into() on_toggle_theme=toggle_theme />
        }
    };

    let content = move || {
        view! {
            <GameArea
                game=game.into()
                seats=seats.into()
                locked=locked
                notice=notice.into()
                on_notice=Callback::new(move |_: ()| start_bot_game(game.with_untracked(|g| g.mode)))
                on_roll=Callback::new(move |_: ()| act(Action::Roll(throw_dice(&mut store::random))))
                on_move=Callback::new(move |id: String| act(Action::Move(id)))
                on_play_again=Callback::new(move |_: ()| {
                    let mode = game.with_untracked(|g| g.mode);
                    if in_online.get_untracked() { act(Action::New(mode)) } else { start_bot_game(mode) }
                })
            />
            <MoveHistory
                game_id=Signal::derive(move || online.session.with(|s| s.as_ref().map(|s| format_code(&s.code))).unwrap_or_else(|| game_id.get()))
                moves=Signal::derive(move || game.with(|g| g.moves.clone()))
                online_code=Signal::derive(move || online.session.with(|s| s.as_ref().map(|s| s.code.clone())))
                on_leave=Callback::new(move |_: ()| start_bot_game(game.with_untracked(|g| g.mode)))
            />
            {move || match modal.get() {
                None => ().into_any(),
                Some(ModalKind::Learn) => view! { <LearnModal on_close=close /> }.into_any(),
                Some(ModalKind::Settings) => view! {
                    <SettingsModal bot_choice=bot_choice.into() sound=sound color=my_color
                        on_bot_choice=change_bot_choice on_close=close />
                }.into_any(),
                Some(ModalKind::Account) => view! {
                    <AccountModal on_close=close on_open_privacy=Callback::new(move |_: ()| modal.set(Some(ModalKind::Privacy))) />
                }.into_any(),
                Some(ModalKind::About) => view! {
                    <InfoModal on_close=close on_open_privacy=Callback::new(move |_: ()| modal.set(Some(ModalKind::Privacy))) />
                }.into_any(),
                Some(ModalKind::Privacy) => view! { <PrivacyModal on_close=close /> }.into_any(),
                Some(ModalKind::Online) => view! {
                    <OnlineModal intent=online_intent.get_untracked() color=my_color.into() on_close=close
                        on_open_account=Callback::new(move |_: ()| modal.set(Some(ModalKind::Account)))
                        on_cancel_game=Callback::new(move |_: ()| { online.leave_now(); modal.set(None); }) />
                }.into_any(),
            }}
        }
    };

    let color_style = move || color_variables(&colors.get());
    let mobile = Memo::new(move |_| viewport.get().0);

    view! {
        {move || debug.then(|| view! { <components::DebugInfo mobile=mobile.get() /> })}
        {move || if mobile.get() {
            view! {
                <div class="app app-mobile" style=color_style>
                    <MobileBar on_menu=Callback::new(move |_: ()| menu_open.set(true)) theme=theme.into() on_toggle_theme=toggle_theme />
                    {content()}
                    <Show when=move || menu_open.get()>
                        <div class="drawer-backdrop" on:click=move |_| menu_open.set(false)>
                            <div class="drawer" on:click=|e| e.stop_propagation()>{sidebar()}</div>
                        </div>
                    </Show>
                </div>
            }.into_any()
        } else {
            view! {
                <div
                    class="app"
                    style=move || format!(
                        "{} width: {STAGE_WIDTH}px; height: {STAGE_HEIGHT}px; transform: translate(-50%, -50%) scale({});",
                        color_style(), viewport.get().1,
                    )
                >
                    {sidebar()}
                    {content()}
                </div>
            }.into_any()
        }}
    }
}
