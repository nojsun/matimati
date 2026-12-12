//! The bots: six Maya rulers with three personalities. A bot always plays B.

use crate::game::{target_col, GameState, Piece, Player, COLS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Personality {
    Aggressive,
    Defensive,
    Moderate,
}

impl Personality {
    pub fn id(self) -> &'static str {
        match self {
            Personality::Aggressive => "aggressive",
            Personality::Defensive => "defensive",
            Personality::Moderate => "moderate",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bot {
    pub id: &'static str,
    pub name: &'static str,
    pub personality: Personality,
}

pub const BOTS: [Bot; 6] = [
    Bot { id: "yaax-kuk-mo", name: "Ya'ax K'uk' Mo'", personality: Personality::Aggressive },
    Bot { id: "siyaj-kaak", name: "Siyaj K'áak'", personality: Personality::Aggressive },
    Bot { id: "chan-kawil", name: "Chan K'awil", personality: Personality::Defensive },
    Bot { id: "kaan-baalam", name: "Kaan Báalam", personality: Personality::Defensive },
    Bot { id: "kinich-paakal", name: "K'inich Paakal", personality: Personality::Moderate },
    Bot { id: "chan-yoopat", name: "Chan Yo'opat", personality: Personality::Moderate },
];

pub fn bot_by_id(id: &str) -> Option<Bot> {
    BOTS.into_iter().find(|b| b.id == id)
}

/// The chosen bot, or a random one for "random" (or an unknown id).
pub fn pick_bot(choice: &str, random: &mut impl FnMut() -> f64) -> Bot {
    bot_by_id(choice).unwrap_or_else(|| BOTS[((random() * BOTS.len() as f64) as usize).min(BOTS.len() - 1)])
}

/// Chance of each roll with four two-sided dice, where no marks counts as 5.
const ROLL_ODDS: [(i32, f64); 5] = [(1, 4.0 / 16.0), (2, 6.0 / 16.0), (3, 4.0 / 16.0), (4, 1.0 / 16.0), (5, 1.0 / 16.0)];

/// Chance that the enemy can capture this piece with their next roll.
fn risk(state: &GameState, piece: &Piece) -> f64 {
    if piece.col == piece.player.home_col() {
        return 0.0;
    }
    let enemy = piece.player.other();
    let mut chance = 0.0;
    for (roll, odds) in ROLL_ODDS {
        let enemy_turn = GameState { turn: enemy, roll: Some(roll), winner: None, ..state.clone() };
        let threatened = state
            .pieces
            .iter()
            .any(|e| e.player == enemy && target_col(e, roll) == piece.col && enemy_turn.can_move(e));
        if threatened {
            chance += odds;
        }
    }
    chance
}

/// Chance that this piece can capture an enemy with its owner's next roll.
fn threat(state: &GameState, piece: &Piece) -> f64 {
    let enemy = piece.player.other();
    let mut chance = 0.0;
    for (roll, odds) in ROLL_ODDS {
        let col = target_col(piece, roll);
        let my_turn = GameState { turn: piece.player, roll: Some(roll), winner: None, ..state.clone() };
        let can_hit = col != enemy.home_col()
            && my_turn.can_move(piece)
            && state.pieces.iter().any(|e| e.player == enemy && e.col == col);
        if can_hit {
            chance += odds;
        }
    }
    chance
}

fn travelled(piece: &Piece) -> i32 {
    match piece.player {
        Player::A => piece.col,
        Player::B => COLS - 1 - piece.col,
    }
}

/// How much each personality values a capture, a crown, ground gained, lining up a capture for
/// next turn, and the danger to the moved piece and to the rest of its team afterwards. Noise
/// keeps the bots from being fully predictable.
struct Weights {
    capture: f64,
    crown: f64,
    progress: f64,
    threat: f64,
    risk: f64,
    team_risk: f64,
    noise: f64,
}

fn weights(p: Personality) -> Weights {
    match p {
        Personality::Aggressive => Weights { capture: 20.0, crown: 6.0, progress: 1.0, threat: 6.0, risk: 0.0, team_risk: 0.0, noise: 0.5 },
        Personality::Defensive => Weights { capture: 3.0, crown: 6.0, progress: 0.2, threat: 0.0, risk: 20.0, team_risk: 8.0, noise: 0.5 },
        Personality::Moderate => Weights { capture: 8.0, crown: 6.0, progress: 0.5, threat: 2.0, risk: 6.0, team_risk: 2.0, noise: 1.5 },
    }
}

/// Picks the bot's piece to move for the current roll, or `None` if none can move.
pub fn choose_move(state: &GameState, personality: Personality, random: &mut impl FnMut() -> f64) -> Option<String> {
    let me = state.turn;
    let enemy = me.other();
    let w = weights(personality);
    let mut best = None;
    let mut best_score = f64::NEG_INFINITY;

    for piece in state.legal_moves() {
        let next = state.move_piece(&piece.id);
        // Net change in the capture score: a rescue also takes a point from the enemy, and a
        // truce wipes both scores.
        let capture_gain = (*next.captured.get(me) as f64 - *state.captured.get(me) as f64)
            - (*next.captured.get(enemy) as f64 - *state.captured.get(enemy) as f64);
        let moved = next.piece(&piece.id);
        let progress = match moved {
            Some(m) => travelled(m) - travelled(piece),
            None => COLS - 1 - travelled(piece),
        } as f64;
        let team_risk: f64 = next
            .pieces
            .iter()
            .filter(|p| p.player == me && p.id != piece.id)
            .map(|p| risk(&next, p))
            .sum();
        let won = next.winner.and_then(|w| w.player()) == Some(me);

        let score = if won { 1000.0 } else { 0.0 }
            + w.capture * capture_gain
            + w.crown * (*next.crowned.get(me) as f64 - *state.crowned.get(me) as f64)
            + w.progress * progress
            + w.threat * moved.map_or(0.0, |m| threat(&next, m))
            - w.risk * moved.map_or(0.0, |m| risk(&next, m))
            - w.team_risk * team_risk
            + w.noise * random();

        if score > best_score {
            best_score = score;
            best = Some(piece.id.clone());
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Mode, Piece};

    #[test]
    fn aggressive_bot_captures() {
        let mut s = GameState::new(Mode::Race);
        s.turn = Player::B;
        s.pieces = vec![
            Piece { id: "B0".into(), player: Player::B, row: 0, col: 8 },
            Piece { id: "B1".into(), player: Player::B, row: 1, col: 10 },
            Piece { id: "A2".into(), player: Player::A, row: 2, col: 6 },
        ];
        let s = s.apply_roll(&[true, true, false, false]);
        assert_eq!(choose_move(&s, Personality::Aggressive, &mut || 0.0).as_deref(), Some("B0"));
    }

    #[test]
    fn takes_the_winning_move() {
        let mut s = GameState::new(Mode::Race);
        s.turn = Player::B;
        s.crowned.b = 4;
        s.pieces = vec![
            Piece { id: "B0".into(), player: Player::B, row: 0, col: 1 },
            Piece { id: "B1".into(), player: Player::B, row: 1, col: 10 },
        ];
        let s = s.apply_roll(&[true, false, false, false]);
        for p in [Personality::Aggressive, Personality::Defensive, Personality::Moderate] {
            assert_eq!(choose_move(&s, p, &mut || 0.5).as_deref(), Some("B0"));
        }
    }

    #[test]
    fn plays_whole_games() {
        // Two bots finish games in both modes without getting stuck.
        let mut seed = 7u64;
        let mut random = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for mode in Mode::ALL {
            let mut s = GameState::new(mode);
            for _ in 0..5000 {
                if s.winner.is_some() {
                    break;
                }
                if s.roll.is_none() {
                    let dice = crate::game::throw_dice(&mut random);
                    s = s.apply_roll(&dice);
                } else {
                    let id = choose_move(&s, Personality::Moderate, &mut random).expect("a legal move");
                    s = s.move_piece(&id);
                }
            }
            assert!(s.winner.is_some(), "{mode:?} game did not end");
        }
    }
}
