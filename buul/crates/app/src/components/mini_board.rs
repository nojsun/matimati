//! A small, static board used to illustrate the rules in the Learn popup.

use buul_core::game::{Player, COLUMNS};
use leptos::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PieceState {
    Plain,
    /// Where a piece was.
    Ghost,
    /// Taken by the enemy.
    Captured,
    /// Where it ends up.
    Highlight,
    /// Just crowned.
    Crowned,
}

#[derive(Clone, Copy)]
pub struct DiagramPiece(pub Player, pub i32, pub i32, pub PieceState);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Solid,
    Dashed,
    Blocked,
}

/// An arrow along `row` from column `from` to `to`; a column past the last one (11) draws it
/// running off the end of the board.
#[derive(Clone, Copy)]
pub struct DiagramMove(pub i32, pub i32, pub i32, pub Arrow);

const COL_W: f64 = 30.0;
const GAP: f64 = 2.0;
const ROW_H: f64 = 30.0;
const TOP: f64 = 14.0;
/// Room on the right for arrows that run off the board.
const OVERHANG: f64 = 26.0;
const N: i32 = COLUMNS.len() as i32;
const BOARD_W: f64 = N as f64 * (COL_W + GAP) - GAP;

fn cx(col: i32) -> f64 {
    if col >= N { BOARD_W + OVERHANG - 6.0 } else { col as f64 * (COL_W + GAP) + COL_W / 2.0 }
}

fn cy(row: i32) -> f64 {
    TOP + row as f64 * ROW_H + ROW_H / 2.0
}

fn arrows_svg(moves: &[DiagramMove], height: f64) -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let marker = format!("arrow{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let w = BOARD_W + OVERHANG;
    let mut svg = format!(
        r#"<svg class="mini-arrows" width="{w}" height="{height}"><defs><marker id="{marker}" viewBox="0 0 6 6" refX="5" refY="3" markerWidth="6" markerHeight="6" orient="auto"><path d="M0,0 L6,3 L0,6 z" fill="var(--text)"/></marker></defs>"#
    );
    for &DiagramMove(row, from, to, style) in moves {
        let dir = (to - from).signum() as f64;
        let x1 = cx(from) + dir * 8.0;
        let x2 = if to >= N { cx(to) } else { cx(to) - dir * 13.0 };
        let y = cy(row) - 6.0;
        let lift = (8.0 + (x2 - x1).abs() / 8.0).min(22.0);
        let dash = if style == Arrow::Solid { "" } else { r#" stroke-dasharray="4 3""# };
        let end = if style == Arrow::Blocked { String::new() } else { format!(r#" marker-end="url(#{marker})""#) };
        svg += &format!(
            r#"<path d="M {x1} {y} Q {} {} {x2} {y}" fill="none" stroke="var(--text)" stroke-width="2"{dash}{end}/>"#,
            (x1 + x2) / 2.0,
            y - lift
        );
        if style == Arrow::Blocked {
            svg += &format!(r#"<text x="{x2}" y="{}" class="mini-blocked" text-anchor="middle">✕</text>"#, y + 5.0);
        }
    }
    svg + "</svg>"
}

#[component]
pub fn MiniBoard(
    #[prop(default = 3)] rows: i32,
    pieces: Vec<DiagramPiece>,
    #[prop(optional)] moves: Vec<DiagramMove>,
) -> impl IntoView {
    let height = TOP + rows as f64 * ROW_H + 6.0;
    let width = BOARD_W + OVERHANG;
    view! {
        <div class="mini-board" style=format!("width: {width}px; height: {height}px") aria-hidden="true">
            {(0..N).map(|col| view! {
                <div
                    class=if col % 2 == 1 { "mini-column column-dark" } else { "mini-column column-light" }
                    style=format!("left: {}px; width: {COL_W}px; height: {height}px", col as f64 * (COL_W + GAP))
                >
                    <span class="mini-label">{COLUMNS[col as usize].to_string()}</span>
                </div>
            }).collect_view()}
            <div inner_html=arrows_svg(&moves, height)></div>
            {pieces.into_iter().map(|DiagramPiece(player, col, row, state)| {
                let (class, mark) = match state {
                    PieceState::Plain => ("mini-piece", ""),
                    PieceState::Ghost => ("mini-piece mini-piece-ghost", ""),
                    PieceState::Captured => ("mini-piece mini-piece-captured", "✕"),
                    PieceState::Highlight => ("mini-piece mini-piece-highlight", ""),
                    PieceState::Crowned => ("mini-piece mini-piece-crowned", "♛"),
                };
                let color = if player == Player::A { "var(--teal)" } else { "var(--orange)" };
                view! {
                    <span class=class style=format!("left: {}px; top: {}px; --piece: {color}", cx(col), cy(row))>{mark}</span>
                }
            }).collect_view()}
        </div>
    }
}
