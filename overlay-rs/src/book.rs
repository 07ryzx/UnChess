// 20 Defenses, 20 Strategies, and 20 Gambits (including Caro-Kann & Alien Gambit).

use crate::engine::{Board, Color, Move};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BookCategory {
    Auto,
    Defense,
    Strategy,
    Gambit,
}

impl BookCategory {
    pub fn next(self) -> Self {
        match self {
            BookCategory::Auto => BookCategory::Gambit,
            BookCategory::Gambit => BookCategory::Defense,
            BookCategory::Defense => BookCategory::Strategy,
            BookCategory::Strategy => BookCategory::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            BookCategory::Auto => "Auto",
            BookCategory::Gambit => "Gambit (20)",
            BookCategory::Defense => "Defense (20)",
            BookCategory::Strategy => "Strategy (20)",
        }
    }
    pub fn count(self) -> usize {
        match self {
            BookCategory::Auto => 1,
            _ => 20,
        }
    }
}

pub fn item_name(cat: BookCategory, idx: usize) -> &'static str {
    match cat {
        BookCategory::Auto => "Engine Best",
        BookCategory::Defense => DEFENSES[idx % 20].0,
        BookCategory::Strategy => STRATEGIES[idx % 20].0,
        BookCategory::Gambit => GAMBITS[idx % 20].0,
    }
}

type BookEntry = (&'static str, &'static [(Color, &'static str, &'static str)]);

const W: Color = Color::White;
const B: Color = Color::Black;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
const AFTER_E4: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR";
const AFTER_D4: &str = "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR";
const AFTER_E4_E5: &str = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR";
const AFTER_E4_E5_NF3: &str = "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R";
const AFTER_E4_E5_NF3_NC6: &str = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R";
const AFTER_E4_E5_NF3_NC6_BC4: &str = "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R";
const AFTER_D4_D5: &str = "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR";
const AFTER_D4_D5_C4: &str = "rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR";
const AFTER_D4_NF6: &str = "rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR";
const AFTER_D4_NF6_C4: &str = "rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR";
const AFTER_E4_C5: &str = "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR";

pub const DEFENSES: [BookEntry; 20] = [
    ("Caro-Kann", &[
        (B, AFTER_E4, "c7c6"),
        (B, "rnbqkbnr/pp1ppppp/2p5/8/3PP3/8/PPP2PPP/RNBQKBNR", "d7d5"),
        (B, "rnbqkbnr/pp2pppp/2p5/3p4/3PP3/2N5/PPP2PPP/R1BQKBNR", "d5e4"),
        (B, "rnbqkbnr/pp2pppp/2p5/3pP3/3P4/8/PPP2PPP/RNBQKBNR", "c8f5"),
    ]),
    ("Sicilian Najdorf", &[
        (B, AFTER_E4, "c7c5"),
        (B, "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R", "d7d6"),
        (B, "rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R", "c5d4"),
        (B, "rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R", "g8f6"),
        (B, "rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R", "a7a6"),
    ]),
    ("Sicilian Dragon", &[
        (B, AFTER_E4, "c7c5"),
        (B, "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R", "d7d6"),
        (B, "rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R", "c5d4"),
        (B, "rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R", "g8f6"),
        (B, "rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R", "g7g6"),
    ]),
    ("French Defense", &[
        (B, AFTER_E4, "e7e6"),
        (B, "rnbqkbnr/pppp1ppp/4p3/8/3PP3/8/PPP2PPP/RNBQKBNR", "d7d5"),
    ]),
    ("Scandinavian", &[
        (B, AFTER_E4, "d7d5"),
        (B, "rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR", "d8d5"),
    ]),
    ("Pirc Defense", &[
        (B, AFTER_E4, "d7d6"),
        (B, "rnbqkbnr/ppp1pppp/3p4/8/3PP3/8/PPP2PPP/RNBQKBNR", "g8f6"),
    ]),
    ("Modern Defense", &[
        (B, AFTER_E4, "g7g6"),
        (B, "rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR", "f8g7"),
    ]),
    ("Alekhine Defense", &[
        (B, AFTER_E4, "g8f6"),
        (B, "rnbqkb1r/pppppppp/5n2/4P3/8/8/PPPP1PPP/RNBQKBNR", "f6d5"),
    ]),
    ("Nimzo-Indian", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "e7e6"),
        (B, "rnbqkb1r/pppp1ppp/4pn2/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "f8b4"),
    ]),
    ("King's Indian", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "g7g6"),
        (B, "rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "f8g7"),
    ]),
    ("Grunfeld", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "g7g6"),
        (B, "rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "d7d5"),
    ]),
    ("Queen's Indian", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "e7e6"),
        (B, "rnbqkb1r/pppp1ppp/4pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R", "b7b6"),
    ]),
    ("Slav Defense", &[
        (B, AFTER_D4, "d7d5"),
        (B, AFTER_D4_D5_C4, "c7c6"),
    ]),
    ("Semi-Slav", &[
        (B, AFTER_D4, "d7d5"),
        (B, AFTER_D4_D5_C4, "c7c6"),
        (B, "rnbqkbnr/pp2pppp/2p5/3p4/2PP4/2N2N2/PP2PPPP/R1BQKB1R", "e7e6"),
    ]),
    ("QGD", &[
        (B, AFTER_D4, "d7d5"),
        (B, AFTER_D4_D5_C4, "e7e6"),
    ]),
    ("Dutch Defense", &[
        (B, AFTER_D4, "f7f5"),
    ]),
    ("Benoni Defense", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "c7c5"),
        (B, "rnbqkb1r/pp1ppppp/5n2/2pP4/2P5/8/PP2PPPP/RNBQKBNR", "e7e6"),
    ]),
    ("Philidor", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3, "d7d6"),
    ]),
    ("Petroff", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3, "g8f6"),
    ]),
    ("Owen's Defense", &[
        (B, AFTER_E4, "b7b6"),
    ]),
];

pub const STRATEGIES: [BookEntry; 20] = [
    ("Balanced", &[
        (W, START, "e2e4"),
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_D4, "d7d5"),
    ]),
    ("London System", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "c1f4"),
        (W, AFTER_D4_NF6, "c1f4"),
    ]),
    ("Jobava London", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "b1c3"),
        (W, AFTER_D4_NF6, "b1c3"),
        (W, "rnbqkb1r/ppp1pppp/5n2/3p4/3P4/2N5/PPP1PPPP/R1BQKBNR", "c1f4"),
    ]),
    ("Colle System", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "g1f3"),
        (W, "rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R", "e2e3"),
    ]),
    ("Torre Attack", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_NF6, "g1f3"),
        (W, "rnbqkb1r/pppp1ppp/4pn2/8/3P4/5N2/PPP1PPPP/RNBQKB1R", "c1g5"),
    ]),
    ("Trompowsky", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_NF6, "c1g5"),
    ]),
    ("Catalan", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_NF6, "c2c4"),
        (W, "rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR", "g2g3"),
    ]),
    ("English", &[
        (W, START, "c2c4"),
    ]),
    ("Reti System", &[
        (W, START, "g1f3"),
        (W, "rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R", "c2c4"),
    ]),
    ("King's Indian Atk", &[
        (W, START, "g1f3"),
        (W, "rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R", "g2g3"),
    ]),
    ("Ruy Lopez", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "f1b5"),
    ]),
    ("Italian Game", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "f1c4"),
    ]),
    ("Scotch Game", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "d2d4"),
    ]),
    ("Vienna Game", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "b1c3"),
    ]),
    ("Bishop's Opening", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "f1c4"),
    ]),
    ("Four Knights", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "b1c3"),
    ]),
    ("Bird's Opening", &[
        (W, START, "f2f4"),
    ]),
    ("Larsen's Opening", &[
        (W, START, "b2b3"),
    ]),
    ("Stonewall Attack", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "e2e3"),
    ]),
    ("Closed Sicilian", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_C5, "b1c3"),
    ]),
];

pub const GAMBITS: [BookEntry; 20] = [
    ("Alien Gambit", &[
        (W, START, "e2e4"),
        (W, "rnbqkbnr/pp1ppppp/2p5/8/4P3/8/PPPP1PPP/RNBQKBNR", "d2d4"),
        (W, "rnbqkbnr/pp2pppp/2p5/3p4/3PP3/8/PPP2PPP/RNBQKBNR", "b1c3"),
        (W, "rnbqkbnr/pp2pppp/2p5/8/3Pp3/2N5/PPP2PPP/R1BQKBNR", "c3e4"),
        (W, "rnbqkb1r/pp2pppp/2p2n2/8/3PN3/8/PPP2PPP/R1BQKBNR", "e4g5"),
        (W, "rnbqkb1r/pp2ppp1/2p2n1p/6N1/3P4/8/PPP2PPP/R1BQKBNR", "g5f7"),
    ]),
    ("Scholar's Mate", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "d1h5"),
        (W, "r1bqkbnr/pppp1ppp/2n5/4p2Q/4P3/8/PPPP1PPP/RNB1KBNR", "f1c4"),
        (W, "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR", "h5f7"),
        (W, "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1QPP/RNB1K1NR", "f2f7"),
        (W, "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR", "f3f7"),
    ]),
    ("Queen's Gambit", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "c2c4"),
    ]),
    ("King's Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "f2f4"),
    ]),
    ("Evans Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "f1c4"),
        (W, "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "b2b4"),
    ]),
    ("Vienna Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "b1c3"),
        (W, "rnbqkb1r/pppp1ppp/5n2/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR", "f2f4"),
    ]),
    ("Danish Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "d2d4"),
        (W, "rnbqkbnr/pppp1ppp/8/8/3pP3/8/PPP2PPP/RNBQKBNR", "c2c3"),
    ]),
    ("Scotch Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "d2d4"),
        (W, "r1bqkbnr/pppp1ppp/2n5/8/3pP3/5N2/PPP2PPP/RNBQKB1R", "f1c4"),
    ]),
    ("Smith-Morra", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_C5, "d2d4"),
        (W, "rnbqkbnr/pp1ppppp/8/8/3pP3/8/PPP2PPP/RNBQKBNR", "c2c3"),
    ]),
    ("Blackmar-Diemer", &[
        (W, START, "d2d4"),
        (W, AFTER_D4_D5, "e2e4"),
    ]),
    ("Fried Liver", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "f1c4"),
        (W, "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "f3g5"),
        (W, "r1bqkb1r/ppp2ppp/2n2n2/3Pp1N1/2B5/8/PPPP1PPP/RNBQK2R", "g5f7"),
    ]),
    ("Halloween Gambit", &[
        (W, START, "e2e4"),
        (W, AFTER_E4_E5, "g1f3"),
        (W, AFTER_E4_E5_NF3_NC6, "b1c3"),
        (W, "r1bqkb1r/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R", "f3e5"),
    ]),
    ("Stafford Gambit", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3, "g8f6"),
        (B, "rnbqkb1r/pppp1ppp/5n2/4N3/4P3/8/PPPP1PPP/RNBQKB1R", "b8c6"),
    ]),
    ("Englund Gambit", &[
        (B, AFTER_D4, "e7e5"),
    ]),
    ("Budapest Gambit", &[
        (B, AFTER_D4, "g8f6"),
        (B, AFTER_D4_NF6_C4, "e7e5"),
    ]),
    ("Benko Gambit", &[
        (B, AFTER_D4, "g8f6"),
        (W, AFTER_D4_NF6_C4, "d4d5"),
        (B, AFTER_D4_NF6_C4, "c7c5"),
        (B, "rnbqkb1r/pp1ppppp/5n2/2pP4/2P5/8/PP2PPPP/RNBQKBNR", "b7b5"),
    ]),
    ("Albin Counter", &[
        (B, AFTER_D4, "d7d5"),
        (B, AFTER_D4_D5_C4, "e7e5"),
    ]),
    ("Rousseau Gambit", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3_NC6, "f7f5"),
    ]),
    ("Latvian Gambit", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3, "f7f5"),
    ]),
    ("Traxler", &[
        (B, AFTER_E4, "e7e5"),
        (B, AFTER_E4_E5_NF3_NC6, "f8c5"),
        (B, AFTER_E4_E5_NF3_NC6_BC4, "g8f6"),
        (B, "r1bqkb1r/pppp1ppp/2n2n2/4p1N1/2B1P3/8/PPPP1PPP/RNBQK2R", "f8c5"),
    ]),
];

fn parse_uci(s: &str) -> Option<Move> {
    let b = s.as_bytes();
    if b.len() < 4 { return None; }
    let f1 = b[0].wrapping_sub(b'a');
    let r1 = b[1].wrapping_sub(b'1');
    let f2 = b[2].wrapping_sub(b'a');
    let r2 = b[3].wrapping_sub(b'1');
    if f1 >= 8 || r1 >= 8 || f2 >= 8 || r2 >= 8 { return None; }
    Some(Move { from: r1 * 8 + f1, to: r2 * 8 + f2, promo: 0 })
}

pub fn lookup(board: &Board, cat: BookCategory, idx: usize) -> Option<Move> {
    let fen = board.to_fen();
    let placement = fen.split(' ').next().unwrap_or("");
    let entry: &[BookEntry] = match cat {
        BookCategory::Auto => {
            if placement == START { return parse_uci("e2e4"); }
            return None;
        }
        BookCategory::Defense => &DEFENSES[idx % 20..=(idx % 20)],
        BookCategory::Strategy => &STRATEGIES[idx % 20..=(idx % 20)],
        BookCategory::Gambit => &GAMBITS[idx % 20..=(idx % 20)],
    };
    let legal = board.legal_moves();
    for &(_, lines) in entry {
        for &(side, pos, uci) in lines {
            if side == board.turn && pos == placement {
                if let Some(m) = parse_uci(uci) {
                    if legal.contains(&m) {
                        return Some(m);
                    }
                }
            }
        }
    }
    None
}
