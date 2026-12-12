//! The colours a player can pick for their pieces. `ink` is the text colour on top of it (the
//! Roll button, the scores), dark for the light colours so it stays readable.

use crate::game::{PerPlayer, Player};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceColor {
    pub id: &'static str,
    pub hex: &'static str,
    pub ink: &'static str,
}

pub const PIECE_COLORS: [PieceColor; 10] = [
    PieceColor { id: "turquoise", hex: "#0a8aa8", ink: "#ffffff" },
    PieceColor { id: "orange", hex: "#f39200", ink: "#ffffff" },
    PieceColor { id: "mayaRed", hex: "#b03a2e", ink: "#ffffff" },
    PieceColor { id: "mayaYellow", hex: "#f5d21f", ink: "#2b1d1a" },
    PieceColor { id: "lightGreen", hex: "#7cc650", ink: "#2b1d1a" },
    PieceColor { id: "mexicanPink", hex: "#e4007c", ink: "#ffffff" },
    PieceColor { id: "mayaBlue", hex: "#56a8e6", ink: "#2b1d1a" },
    PieceColor { id: "purple", hex: "#7b4fa6", ink: "#ffffff" },
    PieceColor { id: "cacao", hex: "#7a4b2a", ink: "#ffffff" },
    PieceColor { id: "obsidian", hex: "#2b2b2b", ink: "#ffffff" },
];

pub fn is_piece_color(id: &str) -> bool {
    PIECE_COLORS.iter().any(|c| c.id == id)
}

fn find(id: &str) -> PieceColor {
    PIECE_COLORS.into_iter().find(|c| c.id == id).unwrap_or(PIECE_COLORS[0])
}

/// Each side's colour when nobody picked one.
pub fn default_color(p: Player) -> &'static str {
    match p {
        Player::A => "turquoise",
        Player::B => "orange",
    }
}

/// On each screen your own pick always wins. The other side keeps theirs (or its default) unless
/// it is the same as yours; then it switches to turquoise, or orange if you are turquoise.
pub fn resolve_colors(mine: &str, my_side: Player, theirs: Option<&str>) -> PerPlayer<String> {
    let their_side = my_side.other();
    let mut other = theirs.filter(|t| is_piece_color(t)).unwrap_or(default_color(their_side));
    if other == mine {
        other = if mine == "turquoise" { "orange" } else { "turquoise" };
    }
    let mut colors = PerPlayer { a: String::new(), b: String::new() };
    *colors.get_mut(my_side) = mine.to_string();
    *colors.get_mut(their_side) = other.to_string();
    colors
}

/// The CSS variables the board's player-coloured parts read (see .bg-a, .bg-b in styles.css).
pub fn color_variables(colors: &PerPlayer<String>) -> String {
    let (a, b) = (find(&colors.a), find(&colors.b));
    format!("--color-a: {}; --ink-a: {}; --color-b: {}; --ink-b: {};", a.hex, a.ink, b.hex, b.ink)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clashing_colours_change_on_my_screen() {
        let c = resolve_colors("orange", Player::A, None);
        assert_eq!((c.a.as_str(), c.b.as_str()), ("orange", "turquoise"));
        let c = resolve_colors("purple", Player::B, Some("purple"));
        assert_eq!((c.a.as_str(), c.b.as_str()), ("turquoise", "purple"));
        let c = resolve_colors("cacao", Player::B, Some("mayaRed"));
        assert_eq!(c.a, "mayaRed");
    }
}
