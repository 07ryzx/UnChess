use crate::chess::{Move, Position};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Auto,
    Gambit,
    Defense,
    Strategy,
}

pub struct Opening {
    pub name: &'static str,
    pub lines: &'static [(&'static str, &'static str)],
}

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
const W_E4: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR";
const B_E5: &str = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR";
const W_D4: &str = "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR";
const B_D5: &str = "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR";
const B_C6: &str = "rnbqkbnr/pp1ppppp/2p5/8/4P3/8/PPPP1PPP/RNBQKBNR";
const B_C5: &str = "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR";
#[allow(dead_code)]
const B_E6: &str = "rnbqkbnr/pppp1ppp/4p3/8/4P3/8/PPPP1PPP/RNBQKBNR";
const B_NF6_D4: &str = "rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR";
const W_NF3_E5: &str = "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R";
const B_NC6_NF3: &str = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R";
const W_C4_D5: &str = "rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR";

pub static GAMBITS: [Opening; 20] = [
    Opening { name: "Alien Gambit", lines: &[(START, "e2e4"), (B_C6, "d2d4"), ("rnbqkbnr/pp2pppp/2p5/3p4/3PP3/8/PPP2PPP/RNBQKBNR", "b1c3"), ("rnbqkbnr/pp2pppp/2p5/8/3Pp3/2N5/PPP2PPP/R1BQKBNR", "c3e4"), ("rnbqkb1r/pp2pppp/2p2n2/8/3PN3/8/PPP2PPP/R1BQKBNR", "e4g5"), ("rnbqkb1r/pp2ppp1/2p2n1p/6N1/3P4/8/PPP2PPP/R1BQKBNR", "g5f7")] },
    Opening { name: "Halloween Gambit", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "b1c3"), ("r1bqkb1r/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R", "f3e5"), ("r1bqkb1r/pppp1ppp/5n2/4n3/4P3/2N5/PPPP1PPP/R1BQKB1R", "d2d4")] },
    Opening { name: "Scholar's Mate", lines: &[(START, "e2e4"), (B_E5, "f1c4"), ("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR", "d1h5"), ("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR", "h5f7")] },
    Opening { name: "King's Gambit", lines: &[(START, "e2e4"), (B_E5, "f2f4"), ("rnbqkbnr/pppp1ppp/8/8/4Pp2/8/PPPP2PP/RNBQKBNR", "g1f3")] },
    Opening { name: "Evans Gambit", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "f1c4"), ("r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "b2b4")] },
    Opening { name: "Queen's Gambit", lines: &[(START, "d2d4"), (B_D5, "c2c4"), ("rnbqkbnr/ppp1pppp/8/8/2pP4/8/PP2PPPP/RNBQKBNR", "e2e3")] },
    Opening { name: "Danish Gambit", lines: &[(START, "e2e4"), (B_E5, "d2d4"), ("rnbqkbnr/pppp1ppp/8/8/3pP3/8/PPP2PPP/RNBQKBNR", "c2c3")] },
    Opening { name: "Smith-Morra Gambit", lines: &[(START, "e2e4"), (B_C5, "d2d4"), ("rnbqkbnr/pp1ppppp/8/8/3pP3/8/PPP2PPP/RNBQKBNR", "c2c3")] },
    Opening { name: "Scotch Gambit", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "d2d4"), ("r1bqkbnr/pppp1ppp/2n5/8/3pP3/5N2/PPP2PPP/RNBQKB1R", "f1c4")] },
    Opening { name: "Vienna Gambit", lines: &[(START, "e2e4"), (B_E5, "b1c3"), ("rnbqkb1r/pppp1ppp/5n2/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR", "f2f4")] },
    Opening { name: "Blackmar-Diemer", lines: &[(START, "d2d4"), (B_D5, "e2e4"), ("rnbqkbnr/ppp1pppp/8/8/3Pp3/8/PPP2PPP/RNBQKBNR", "b1c3")] },
    Opening { name: "Stafford Gambit", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "g8f6"), ("rnbqkb1r/pppp1ppp/5n2/4N3/4P3/8/PPPP1PPP/RNBQKB1R", "b8c6"), ("r1bqkb1r/pppp1ppp/2N5/8/4P3/8/PPPP1PPP/RNBQKB1R", "d7c6")] },
    Opening { name: "Englund Gambit", lines: &[(W_D4, "e7e5"), ("rnbqkbnr/pppp1ppp/8/4P3/8/8/PPP1PPPP/RNBQKBNR", "b8c6")] },
    Opening { name: "Budapest Gambit", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "e7e5")] },
    Opening { name: "Benko Gambit", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "c7c5"), ("rnbqkb1r/pp1ppppp/5n2/2pP4/2P5/8/PP2PPPP/RNBQKBNR", "b7b5")] },
    Opening { name: "Albin Countergambit", lines: &[(W_D4, "d7d5"), (W_C4_D5, "e7e5")] },
    Opening { name: "Latvian Gambit", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "f7f5")] },
    Opening { name: "Elephant Gambit", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "d7d5")] },
    Opening { name: "Fried Liver", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "f1c4"), ("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "f3g5")] },
    Opening { name: "Traxler Counterattack", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "b8c6"), ("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "g8f6"), ("r1bqkb1r/pppp1ppp/2n2n2/4p1N1/2B1P3/8/PPPP1PPP/RNBQK2R", "f8c5")] },
];

pub static DEFENSES: [Opening; 20] = [
    Opening { name: "Caro-Kann Defense", lines: &[(W_E4, "c7c6"), ("rnbqkbnr/pp1ppppp/2p5/8/3PP3/8/PPP2PPP/RNBQKBNR", "d7d5"), ("rnbqkbnr/pp2pppp/2p5/3pP3/3P4/8/PPP2PPP/RNBQKBNR", "c8f5")] },
    Opening { name: "Sicilian Najdorf", lines: &[(W_E4, "c7c5"), ("rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R", "d7d6"), ("rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R", "g8f6")] },
    Opening { name: "Sicilian Dragon", lines: &[(W_E4, "c7c5"), ("rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R", "d7d6"), ("rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R", "g7g6")] },
    Opening { name: "French Defense", lines: &[(W_E4, "e7e6"), ("rnbqkbnr/pppp1ppp/4p3/8/3PP3/8/PPP2PPP/RNBQKBNR", "d7d5")] },
    Opening { name: "Scandinavian Defense", lines: &[(W_E4, "d7d5"), ("rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR", "d8d5")] },
    Opening { name: "Pirc Defense", lines: &[(W_E4, "d7d6"), ("rnbqkbnr/ppp1pppp/3p4/8/3PP3/8/PPP2PPP/RNBQKBNR", "g8f6")] },
    Opening { name: "Alekhine Defense", lines: &[(W_E4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/4P3/8/8/PPPP1PPP/RNBQKBNR", "f6d5")] },
    Opening { name: "Modern Defense", lines: &[(W_E4, "g7g6"), ("rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR", "f8g7")] },
    Opening { name: "Petroff Defense", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "g8f6")] },
    Opening { name: "Philidor Defense", lines: &[(W_E4, "e7e5"), (W_NF3_E5, "d7d6")] },
    Opening { name: "Queen's Gambit Declined", lines: &[(W_D4, "d7d5"), (W_C4_D5, "e7e6")] },
    Opening { name: "Slav Defense", lines: &[(W_D4, "d7d5"), (W_C4_D5, "c7c6")] },
    Opening { name: "Semi-Slav Defense", lines: &[(W_D4, "d7d5"), (W_C4_D5, "c7c6"), ("rnbqkbnr/pp2pppp/2p5/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R", "g8f6"), ("rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/2N2N2/PP2PPPP/R1BQKB1R", "e7e6")] },
    Opening { name: "King's Indian Defense", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "g7g6"), ("rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "f8g7")] },
    Opening { name: "Nimzo-Indian Defense", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "e7e6"), ("rnbqkb1r/pppp1ppp/4pn2/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "f8b4")] },
    Opening { name: "Grunfeld Defense", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "g7g6"), ("rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR", "d7d5")] },
    Opening { name: "Dutch Defense", lines: &[(W_D4, "f7f5")] },
    Opening { name: "Benoni Defense", lines: &[(W_D4, "g8f6"), ("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR", "c7c5")] },
    Opening { name: "Tarrasch Defense", lines: &[(W_D4, "d7d5"), (W_C4_D5, "e7e6"), ("rnbqkbnr/ppp2ppp/4p3/3p4/2PP4/2N5/PP2PPPP/R1BQKBNR", "c7c5")] },
    Opening { name: "Owen's Defense", lines: &[(W_E4, "b7b6")] },
];

pub static STRATEGIES: [Opening; 20] = [
    Opening { name: "Ruy Lopez", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "f1b5"), ("r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R", "b5a4")] },
    Opening { name: "Italian Game", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "f1c4"), ("r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "c2c3")] },
    Opening { name: "London System", lines: &[(START, "d2d4"), (B_D5, "c1f4"), (B_NF6_D4, "c1f4"), ("rnbqkb1r/ppp1pppp/5n2/3p4/3P1B2/8/PPP1PPPP/RN1QKBNR", "e2e3")] },
    Opening { name: "Scotch Game", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "d2d4")] },
    Opening { name: "Catalan Opening", lines: &[(START, "d2d4"), (B_NF6_D4, "c2c4"), ("rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR", "g2g3")] },
    Opening { name: "English Opening", lines: &[(START, "c2c4")] },
    Opening { name: "Reti Opening", lines: &[(START, "g1f3"), ("rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R", "c2c4")] },
    Opening { name: "Vienna Game", lines: &[(START, "e2e4"), (B_E5, "b1c3")] },
    Opening { name: "Bishop's Opening", lines: &[(START, "e2e4"), (B_E5, "f1c4")] },
    Opening { name: "Four Knights", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "b1c3")] },
    Opening { name: "Giuoco Piano", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "f1c4"), ("r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R", "d2d3")] },
    Opening { name: "King's Indian Attack", lines: &[(START, "g1f3"), ("rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R", "g2g3")] },
    Opening { name: "Colle System", lines: &[(START, "d2d4"), (B_D5, "g1f3"), ("rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R", "e2e3")] },
    Opening { name: "Torre Attack", lines: &[(START, "d2d4"), (B_NF6_D4, "g1f3"), ("rnbqkb1r/pppp1ppp/4pn2/8/3P4/5N2/PPP1PPPP/RNBQKB1R", "c1g5")] },
    Opening { name: "Trompowsky Attack", lines: &[(START, "d2d4"), (B_NF6_D4, "c1g5")] },
    Opening { name: "Jobava London", lines: &[(START, "d2d4"), (B_D5, "b1c3"), ("rnbqkb1r/ppp1pppp/5n2/3p4/3P4/2N5/PPP1PPPP/R1BQKBNR", "c1f4")] },
    Opening { name: "Bird's Opening", lines: &[(START, "f2f4")] },
    Opening { name: "Larsen's Opening", lines: &[(START, "b2b3")] },
    Opening { name: "Ponziani Opening", lines: &[(START, "e2e4"), (B_E5, "g1f3"), (B_NC6_NF3, "c2c3")] },
    Opening { name: "Closed Sicilian", lines: &[(START, "e2e4"), (B_C5, "b1c3")] },
];

pub fn list(cat: Category) -> &'static [Opening] {
    match cat {
        Category::Gambit => &GAMBITS,
        Category::Defense => &DEFENSES,
        Category::Strategy | Category::Auto => &STRATEGIES,
    }
}

pub fn label(cat: Category, idx: usize) -> &'static str {
    match cat {
        Category::Auto => "Engine Best",
        _ => list(cat).get(idx).map(|o| o.name).unwrap_or("Engine Best"),
    }
}

pub fn lookup(pos: &Position, cat: Category, idx: usize) -> Option<Move> {
    if cat == Category::Auto {
        return None;
    }
    let fen = pos.to_fen();
    let placement = fen.split(' ').next().unwrap_or("");
    let op = list(cat).get(idx)?;
    for &(key, uci) in op.lines {
        if key == placement {
            let mv = Move::from_uci(uci)?;
            if pos.legal_moves().contains(&mv) {
                return Some(mv);
            }
        }
    }
    None
}
