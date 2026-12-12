//! The rules of Buul: the board, the dice, moving, capturing and winning, in its two modes,
//! Ixi'im Beel (a race to crown every piece) and Noj Ba'atel (a battle to capture every enemy).
//!
//! A [`GameState`] serializes to exactly the JSON the online games keep in Firestore, so the
//! security rules (firestore.rules) and games already in progress keep working.

use serde::{Deserialize, Serialize};

pub const COLUMNS: [char; 11] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K'];
pub const COLS: i32 = COLUMNS.len() as i32;
pub const ROWS: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Player {
    A,
    B,
}

impl Player {
    pub fn other(self) -> Player {
        match self {
            Player::A => Player::B,
            Player::B => Player::A,
        }
    }
    /// Player A marches left to right, player B right to left.
    fn direction(self) -> i32 {
        match self {
            Player::A => 1,
            Player::B => -1,
        }
    }
    pub fn home_col(self) -> i32 {
        match self {
            Player::A => 0,
            Player::B => COLS - 1,
        }
    }
    pub fn letter(self) -> &'static str {
        match self {
            Player::A => "A",
            Player::B => "B",
        }
    }
    /// The lower-case suffix of the CSS classes for this side's colour (`bg-a`, `bg-b`).
    pub fn css(self) -> &'static str {
        match self {
            Player::A => "a",
            Player::B => "b",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Race,
    Capture,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Race, Mode::Capture];
    pub fn id(self) -> &'static str {
        match self {
            Mode::Race => "race",
            Mode::Capture => "capture",
        }
    }
    pub fn from_id(id: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.id() == id)
    }
    /// The mode's name, the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Race => "Ixi'im Beel",
            Mode::Capture => "Noj Ba'atel",
        }
    }
}

/// A value for each side, kept as `{ "A": …, "B": … }`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerPlayer<T> {
    #[serde(rename = "A")]
    pub a: T,
    #[serde(rename = "B")]
    pub b: T,
}

impl<T> PerPlayer<T> {
    pub fn get(&self, p: Player) -> &T {
        match p {
            Player::A => &self.a,
            Player::B => &self.b,
        }
    }
    pub fn get_mut(&mut self, p: Player) -> &mut T {
        match p {
            Player::A => &mut self.a,
            Player::B => &mut self.b,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub id: String,
    pub player: Player,
    pub row: i32,
    pub col: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Move {
    pub player: Player,
    pub label: String,
}

/// The capture made by the previous move, if it was one. Noj Ba'atel uses it for rescues and
/// truces: `exchange` lists every piece involved so far, `score_before` the scores before it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastCapture {
    pub by: String,
    pub victim: String,
    pub rescue: bool,
    pub exchange: Vec<String>,
    pub score_before: PerPlayer<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    Rescue,
    Truce,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Winner {
    A,
    B,
    #[serde(rename = "draw")]
    Draw,
}

impl Winner {
    pub fn player(self) -> Option<Player> {
        match self {
            Winner::A => Some(Player::A),
            Winner::B => Some(Player::B),
            Winner::Draw => None,
        }
    }
}

impl From<Player> for Winner {
    fn from(p: Player) -> Self {
        match p {
            Player::A => Winner::A,
            Player::B => Winner::B,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    pub mode: Mode,
    pub pieces: Vec<Piece>,
    /// Pieces captured in Noj Ba'atel, kept so a rescue or truce can bring them back.
    #[serde(default)]
    pub out: Vec<Piece>,
    pub crowned: PerPlayer<u32>,
    pub captured: PerPlayer<u32>,
    pub dice: PerPlayer<Option<Vec<bool>>>,
    pub roll: Option<i32>,
    pub turn: Player,
    #[serde(default)]
    pub moves: Vec<Move>,
    #[serde(default)]
    pub last_capture: Option<LastCapture>,
    /// A special outcome of the last move, for the board to announce.
    #[serde(default)]
    pub event: Option<Event>,
    #[serde(default)]
    pub winner: Option<Winner>,
}

impl GameState {
    pub fn new(mode: Mode) -> Self {
        let mut pieces = Vec::new();
        for row in 0..ROWS {
            pieces.push(Piece { id: format!("A{row}"), player: Player::A, row, col: 0 });
            pieces.push(Piece { id: format!("B{row}"), player: Player::B, row, col: COLS - 1 });
        }
        GameState {
            mode,
            pieces,
            out: Vec::new(),
            crowned: PerPlayer::default(),
            captured: PerPlayer::default(),
            dice: PerPlayer::default(),
            roll: None,
            turn: Player::A,
            moves: Vec::new(),
            last_capture: None,
            event: None,
            winner: None,
        }
    }

    pub fn piece(&self, id: &str) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.id == id)
    }

    /// The pieces that can move with the current roll.
    pub fn legal_moves(&self) -> Vec<&Piece> {
        self.pieces.iter().filter(|p| self.can_move(p)).collect()
    }

    pub fn can_move(&self, piece: &Piece) -> bool {
        let Some(roll) = self.roll else { return false };
        if self.winner.is_some() || piece.player != self.turn {
            return false;
        }
        let col = target_col(piece, roll);
        // Reaching or overshooting the end crowns the piece or sends it back to base.
        if !on_board(col) || col == piece.player.other().home_col() {
            return true;
        }
        // A team can have only one piece per column outside its home column.
        !self.pieces.iter().any(|p| p.player == piece.player && p.col == col)
    }

    fn end_turn(mut self) -> Self {
        self.roll = None;
        self.turn = self.turn.other();
        self
    }

    /// Applies a throw of the four dice. With no legal move the turn passes.
    pub fn apply_roll(&self, dice: &[bool]) -> Self {
        if self.roll.is_some() || self.winner.is_some() {
            return self.clone();
        }
        let roll = dice_value(dice);
        let mut next = self.clone();
        *next.dice.get_mut(self.turn) = Some(dice.to_vec());
        next.roll = Some(roll);
        if !next.legal_moves().is_empty() {
            return next;
        }
        next.last_capture = None;
        next.event = None;
        next.moves.push(Move { player: self.turn, label: format!("{roll}-pass") });
        next.end_turn()
    }

    /// Where a piece would end up with the current roll, or `None` if it cannot move.
    pub fn preview_move(&self, piece_id: &str) -> Option<MovePreview> {
        let piece = self.piece(piece_id)?;
        if !self.can_move(piece) {
            return None;
        }
        let col = target_col(piece, self.roll?);
        let last_col = piece.player.other().home_col();

        // In the race a piece is crowned only by landing exactly on the last column.
        if self.mode == Mode::Race && col == last_col {
            return Some(MovePreview { kind: MoveKind::Crown, col: last_col, captured_id: None, effect: None });
        }
        // Overshooting the end (or, in capture mode, reaching it) sends the piece back to base.
        if !on_board(col) || col == last_col {
            return Some(MovePreview { kind: MoveKind::Base, col: piece.player.home_col(), captured_id: None, effect: None });
        }
        // Moving into a column held by an enemy captures it, whatever its row. Nobody ever lands
        // in the enemy's home column, so pieces waiting at home are safe.
        let Some(enemy) = self.pieces.iter().find(|p| p.player != piece.player && p.col == col) else {
            return Some(MovePreview { kind: MoveKind::Move, col, captured_id: None, effect: None });
        };
        // In Noj Ba'atel, capturing the piece that made the previous move's capture is special:
        // if that capture was itself a rescue it's a truce; otherwise it rescues the piece it took.
        let effect = match &self.last_capture {
            Some(last) if self.mode == Mode::Capture && last.by == enemy.id => {
                Some(if last.rescue { Event::Truce } else { Event::Rescue })
            }
            _ => None,
        };
        Some(MovePreview { kind: MoveKind::Capture, col, captured_id: Some(enemy.id.clone()), effect })
    }

    /// Moves a piece with the current roll and passes the turn.
    pub fn move_piece(&self, piece_id: &str) -> Self {
        let Some(preview) = self.preview_move(piece_id) else { return self.clone() };
        let piece = self.piece(piece_id).cloned().expect("previewed piece exists");
        let mut crowned = self.crowned;
        let mut captured = self.captured;
        let mut pieces: Vec<Piece> = self.pieces.iter().filter(|p| p.id != piece.id).cloned().collect();
        let mut out = self.out.clone();
        let mut last_capture = None;
        let mut to = COLUMNS[preview.col as usize].to_string();

        if preview.kind == MoveKind::Crown {
            *crowned.get_mut(piece.player) += 1;
            to = "♛".into();
        } else {
            pieces.push(Piece { col: preview.col, ..piece.clone() });
            if preview.kind == MoveKind::Capture {
                let enemy_id = preview.captured_id.clone().expect("a capture names its victim");
                let enemy = pieces.iter().find(|p| p.id == enemy_id).cloned().expect("victim on board");
                pieces.retain(|p| p.id != enemy.id);
                *captured.get_mut(piece.player) += 1;
                to.push('×');
                if self.mode == Mode::Race {
                    // In the race the captured piece starts over.
                    pieces.push(Piece { col: enemy.player.home_col(), ..enemy });
                } else {
                    // In capture mode it is out of the game...
                    out.push(enemy.clone());
                    let previous = self.last_capture.clone();
                    match (preview.effect, previous) {
                        (Some(Event::Rescue), Some(previous)) => {
                            // ...unless it rescues the piece the enemy just took: that piece
                            // returns to base and the enemy loses the point for it.
                            if let Some(i) = out.iter().position(|p| p.id == previous.victim) {
                                let rescued = out.remove(i);
                                pieces.push(Piece { col: rescued.player.home_col(), ..rescued });
                            }
                            let lost = captured.get_mut(enemy.player);
                            *lost = lost.saturating_sub(1);
                            let mut exchange = previous.exchange.clone();
                            exchange.push(piece.id.clone());
                            last_capture = Some(LastCapture {
                                by: piece.id.clone(),
                                victim: enemy.id.clone(),
                                rescue: true,
                                exchange,
                                score_before: previous.score_before,
                            });
                            to.push('↺');
                        }
                        (Some(Event::Truce), Some(previous)) => {
                            // Capturing the rescuer straight back is a truce: every piece involved
                            // in the exchange returns to base, and its points are cancelled.
                            let mut involved = previous.exchange.clone();
                            involved.push(piece.id.clone());
                            involved.push(enemy.id.clone());
                            let is_involved = |p: &Piece| involved.contains(&p.id);
                            let returning: Vec<Piece> = pieces
                                .iter()
                                .chain(out.iter())
                                .filter(|p| is_involved(p))
                                .map(|p| Piece { col: p.player.home_col(), ..p.clone() })
                                .collect();
                            pieces.retain(|p| !is_involved(p));
                            pieces.extend(returning);
                            out.retain(|p| !is_involved(p));
                            captured = previous.score_before;
                            to.push('⟲');
                        }
                        _ => {
                            last_capture = Some(LastCapture {
                                by: piece.id.clone(),
                                victim: enemy.id.clone(),
                                rescue: false,
                                exchange: vec![piece.id.clone(), enemy.id.clone()],
                                score_before: self.captured,
                            });
                        }
                    }
                }
            }
        }

        let roll = self.roll.unwrap_or(0);
        let mut moves = self.moves.clone();
        moves.push(Move { player: piece.player, label: format!("{roll}-{},{to}", COLUMNS[piece.col as usize]) });
        GameState {
            pieces,
            out,
            crowned,
            captured,
            last_capture,
            event: preview.effect,
            winner: find_winner(self.mode, &crowned, &captured),
            moves,
            ..self.clone()
        }
        .end_turn()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Move,
    Capture,
    Crown,
    Base,
}

impl MoveKind {
    pub fn id(self) -> &'static str {
        match self {
            MoveKind::Move => "move",
            MoveKind::Capture => "capture",
            MoveKind::Crown => "crown",
            MoveKind::Base => "base",
        }
    }
}

/// Where a piece would land: `col` is the column it ends on (the last column when it is crowned,
/// its own home column when it goes back to base). A capture in Noj Ba'atel can also rescue a
/// piece or trigger a truce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovePreview {
    pub kind: MoveKind,
    pub col: i32,
    pub captured_id: Option<String>,
    pub effect: Option<Event>,
}

fn on_board(col: i32) -> bool {
    (0..COLS).contains(&col)
}

pub fn target_col(piece: &Piece, roll: i32) -> i32 {
    piece.col + piece.player.direction() * roll
}

/// Four two-faced dice: `random` returns numbers in [0, 1).
pub fn throw_dice(random: &mut impl FnMut() -> f64) -> Vec<bool> {
    (0..4).map(|_| random() < 0.5).collect()
}

/// The roll is the number of marked faces, and no marks counts as 5.
pub fn dice_value(dice: &[bool]) -> i32 {
    match dice.iter().filter(|d| **d).count() {
        0 => 5,
        n => n as i32,
    }
}

/// Race: first to crown all five pieces. Capture: first to capture all five enemy pieces.
fn find_winner(mode: Mode, crowned: &PerPlayer<u32>, captured: &PerPlayer<u32>) -> Option<Winner> {
    let score = if mode == Mode::Race { crowned } else { captured };
    [Player::A, Player::B].into_iter().find(|p| *score.get(*p) == ROWS as u32).map(Winner::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roll(state: &GameState, n: usize) -> GameState {
        // n marked faces (0 = a roll of 5).
        let dice: Vec<bool> = (0..4).map(|i| i < n).collect();
        state.apply_roll(&dice)
    }

    #[test]
    fn json_matches_the_javascript_shape() {
        let state = GameState::new(Mode::Race);
        let json = serde_json::to_value(&state).unwrap();
        assert_eq!(json["mode"], "race");
        assert_eq!(json["turn"], "A");
        assert_eq!(json["crowned"], serde_json::json!({ "A": 0, "B": 0 }));
        assert_eq!(json["dice"], serde_json::json!({ "A": null, "B": null }));
        assert_eq!(json["lastCapture"], serde_json::Value::Null);
        assert_eq!(json["winner"], serde_json::Value::Null);
        assert_eq!(json["pieces"][1], serde_json::json!({ "id": "B0", "player": "B", "row": 0, "col": 10 }));
        let back: GameState = serde_json::from_value(json).unwrap();
        assert_eq!(back, state);
    }

    #[test]
    fn reads_a_state_written_by_the_javascript_version() {
        let js = r#"{"mode":"capture","pieces":[{"id":"A0","player":"A","row":0,"col":3}],"out":[],
            "crowned":{"A":0,"B":0},"captured":{"A":1,"B":0},"dice":{"A":[true,false,true,false],"B":null},
            "roll":null,"turn":"B","moves":[{"player":"A","label":"2-A,C"}],
            "lastCapture":{"by":"A0","victim":"B2","rescue":false,"exchange":["A0","B2"],"scoreBefore":{"A":0,"B":0}},
            "event":null,"winner":null}"#;
        let state: GameState = serde_json::from_str(js).unwrap();
        assert_eq!(state.captured.a, 1);
        assert_eq!(state.last_capture.unwrap().victim, "B2");
    }

    #[test]
    fn dice() {
        assert_eq!(dice_value(&[false; 4]), 5);
        assert_eq!(dice_value(&[true, false, true, false]), 2);
        assert_eq!(dice_value(&[true; 4]), 4);
    }

    #[test]
    fn moving_and_one_piece_per_column() {
        let s = roll(&GameState::new(Mode::Race), 2);
        assert_eq!(s.roll, Some(2));
        assert_eq!(s.legal_moves().len(), 5);
        let s = s.move_piece("A0");
        assert_eq!(s.piece("A0").unwrap().col, 2);
        assert_eq!(s.turn, Player::B);
        assert_eq!(s.moves[0].label, "2-A,C");
        // B moves, then A with a 2 cannot put a second piece on column C.
        let s = roll(&s, 1).move_piece("B0");
        let s = roll(&s, 2);
        assert!(!s.can_move(s.piece("A1").unwrap()));
        assert!(s.can_move(s.piece("A0").unwrap()));
    }

    #[test]
    fn race_capture_sends_home_and_crowning_needs_exact_roll() {
        let mut s = GameState::new(Mode::Race);
        s.pieces = vec![
            Piece { id: "A0".into(), player: Player::A, row: 0, col: 2 },
            Piece { id: "B2".into(), player: Player::B, row: 2, col: 4 },
            Piece { id: "A1".into(), player: Player::A, row: 1, col: 8 },
        ];
        let r = roll(&s, 2);
        let p = r.preview_move("A0").unwrap();
        assert_eq!(p.kind, MoveKind::Capture);
        let after = r.move_piece("A0");
        assert_eq!(after.piece("B2").unwrap().col, 10);
        assert_eq!(after.captured.a, 1);
        assert_eq!(r.preview_move("A1").unwrap().kind, MoveKind::Crown);
        let crowned = r.move_piece("A1");
        assert_eq!(crowned.crowned.a, 1);
        assert!(crowned.piece("A1").is_none());
        let over = roll(&s, 3);
        assert_eq!(over.preview_move("A1").unwrap(), MovePreview { kind: MoveKind::Base, col: 0, captured_id: None, effect: None });
    }

    #[test]
    fn rescue_and_truce() {
        let mut s = GameState::new(Mode::Capture);
        s.pieces = vec![
            Piece { id: "A0".into(), player: Player::A, row: 0, col: 2 },
            Piece { id: "B2".into(), player: Player::B, row: 2, col: 4 },
            Piece { id: "B3".into(), player: Player::B, row: 3, col: 6 },
            Piece { id: "A4".into(), player: Player::A, row: 4, col: 3 },
        ];
        // A captures B2 on E.
        let s = roll(&s, 2).move_piece("A0");
        assert_eq!(s.out.len(), 1);
        // B3 (G) captures A0 back with a 2: a rescue, B2 returns to base and A loses its point.
        let s = roll(&s, 2);
        assert_eq!(s.preview_move("B3").unwrap().effect, Some(Event::Rescue));
        let s = s.move_piece("B3");
        assert_eq!(s.event, Some(Event::Rescue));
        assert_eq!(s.captured, PerPlayer { a: 0, b: 1 });
        assert_eq!(s.piece("B2").unwrap().col, 10);
        assert!(s.moves.last().unwrap().label.ends_with('↺'));
        // A4 (D) captures the rescuer on E with a 1: a truce, all back to base, scores reset.
        let s = roll(&s, 1);
        assert_eq!(s.preview_move("A4").unwrap().effect, Some(Event::Truce));
        let s = s.move_piece("A4");
        assert_eq!(s.event, Some(Event::Truce));
        assert_eq!(s.captured, PerPlayer { a: 0, b: 0 });
        assert!(s.out.is_empty());
        for id in ["A0", "A4"] {
            assert_eq!(s.piece(id).unwrap().col, 0);
        }
        for id in ["B2", "B3"] {
            assert_eq!(s.piece(id).unwrap().col, 10);
        }
    }

    #[test]
    fn no_legal_move_passes() {
        // A front piece can always move, so a turn passes only when a side has no piece left.
        let mut s = GameState::new(Mode::Race);
        s.pieces.retain(|p| p.player == Player::B);
        let s = roll(&s, 1);
        assert_eq!(s.turn, Player::B);
        assert_eq!(s.roll, None);
        assert_eq!(s.moves[0].label, "1-pass");
    }

    #[test]
    fn winning() {
        let mut s = GameState::new(Mode::Race);
        s.crowned.a = 4;
        s.pieces = vec![Piece { id: "A0".into(), player: Player::A, row: 0, col: 9 }];
        let s = roll(&s, 1).move_piece("A0");
        assert_eq!(s.winner, Some(Winner::A));
        assert!(roll(&s, 1).roll.is_none());
    }
}
