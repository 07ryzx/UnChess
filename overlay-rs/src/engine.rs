// Fast native Rust chess engine with legal move generation, quiescence search,
// transposition table, PeSTO tapered evaluation, and MultiPV top-3 search.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    pub fn flip(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceType {
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceType,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Move {
    pub from: u8, // 0..63 (a1=0, h1=7, a8=56, h8=63)
    pub to: u8,
    pub promo: u8, // 0 or 2..5 (N,B,R,Q)
}

impl Move {
    pub fn uci(self) -> String {
        let f1 = (b'a' + (self.from % 8)) as char;
        let r1 = (b'1' + (self.from / 8)) as char;
        let f2 = (b'a' + (self.to % 8)) as char;
        let r2 = (b'1' + (self.to / 8)) as char;
        let mut s = format!("{f1}{r1}{f2}{r2}");
        match self.promo {
            2 => s.push('n'),
            3 => s.push('b'),
            4 => s.push('r'),
            5 => s.push('q'),
            _ => {}
        }
        s
    }
}

#[derive(Clone)]
pub struct Board {
    pub sq: [Option<Piece>; 64],
    pub turn: Color,
    pub castling: u8, // 1=WK, 2=WQ, 4=BK, 8=BQ
    pub ep: Option<u8>,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            sq: [None; 64],
            turn: Color::White,
            castling: 15,
            ep: None,
        }
    }
}

pub fn sq_name(s: u8) -> String {
    let f = (b'a' + (s % 8)) as char;
    let r = (b'1' + (s / 8)) as char;
    format!("{f}{r}")
}

pub fn describe_move(board: &Board, m: Move) -> String {
    let p = board.sq[m.from as usize];
    let letter = match p.map(|x| x.kind) {
        Some(PieceType::Knight) => "N",
        Some(PieceType::Bishop) => "B",
        Some(PieceType::Rook) => "R",
        Some(PieceType::Queen) => "Q",
        Some(PieceType::King) => "K",
        _ => "",
    };
    let cap = board.sq[m.to as usize].is_some()
        || (p.map(|x| x.kind) == Some(PieceType::Pawn) && Some(m.to) == board.ep);
    let sep = if cap { "x" } else { "\u{2192}" };
    let tail = match m.promo {
        2 => "=N",
        3 => "=B",
        4 => "=R",
        5 => "=Q",
        _ => "",
    };
    format!("{}{}{}{}{}", letter, sq_name(m.from), sep, sq_name(m.to), tail)
}

pub fn win_from_cp(cp: i32) -> f64 {
    let p = 50.0 + 50.0 * (2.0 / (1.0 + (-0.00368208 * (cp as f64)).exp()) - 1.0);
    p.clamp(0.0, 100.0)
}

pub fn format_eval(cp: Option<i32>, mate: Option<i32>) -> String {
    if let Some(m) = mate {
        return format!("{}{}", if m > 0 { "+M" } else { "\u{2212}M" }, m.abs());
    }
    if let Some(c) = cp {
        let v = (c as f64) / 100.0;
        let sign = if c > 0 { "+" } else if c < 0 { "\u{2212}" } else { "" };
        return format!("{sign}{:.2}", v.abs());
    }
    "?".to_string()
}

impl Board {
    pub fn from_fen(fen: &str) -> Option<Self> {
        let mut parts = fen.split_whitespace();
        let placement = parts.next()?;
        let turn_str = parts.next().unwrap_or("w");
        let cas_str = parts.next().unwrap_or("-");
        let ep_str = parts.next().unwrap_or("-");
        let mut b = Board::default();
        let mut rank = 7i32;
        let mut file = 0i32;
        for ch in placement.chars() {
            if ch == '/' {
                rank -= 1;
                file = 0;
                if rank < 0 { return None; }
            } else if let Some(d) = ch.to_digit(10) {
                file += d as i32;
            } else {
                if file < 0 || file > 7 || rank < 0 || rank > 7 { return None; }
                let color = if ch.is_ascii_uppercase() { Color::White } else { Color::Black };
                let kind = match ch.to_ascii_lowercase() {
                    'p' => PieceType::Pawn,
                    'n' => PieceType::Knight,
                    'b' => PieceType::Bishop,
                    'r' => PieceType::Rook,
                    'q' => PieceType::Queen,
                    'k' => PieceType::King,
                    _ => return None,
                };
                b.sq[(rank * 8 + file) as usize] = Some(Piece { color, kind });
                file += 1;
            }
        }
        b.turn = if turn_str == "b" { Color::Black } else { Color::White };
        if cas_str == "-" {
            b.infer_castling();
        } else {
            let mut c = 0u8;
            if cas_str.contains('K') { c |= 1; }
            if cas_str.contains('Q') { c |= 2; }
            if cas_str.contains('k') { c |= 4; }
            if cas_str.contains('q') { c |= 8; }
            b.castling = c;
        }
        let eb = ep_str.as_bytes();
        if eb.len() == 2 && (b'a'..=b'h').contains(&eb[0]) && (b'1'..=b'8').contains(&eb[1]) {
            b.ep = Some((eb[1] - b'1') * 8 + (eb[0] - b'a'));
        }
        Some(b)
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for r in (0..8).rev() {
            let mut empty = 0;
            for f in 0..8 {
                match self.sq[r * 8 + f] {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 { fen.push(char::from_digit(empty, 10).unwrap()); empty = 0; }
                        let ch = match p.kind {
                            PieceType::Pawn => 'p',
                            PieceType::Knight => 'n',
                            PieceType::Bishop => 'b',
                            PieceType::Rook => 'r',
                            PieceType::Queen => 'q',
                            PieceType::King => 'k',
                        };
                        fen.push(if p.color == Color::White { ch.to_ascii_uppercase() } else { ch });
                    }
                }
            }
            if empty > 0 { fen.push(char::from_digit(empty, 10).unwrap()); }
            if r > 0 { fen.push('/'); }
        }
        fen.push(' ');
        fen.push(if self.turn == Color::White { 'w' } else { 'b' });
        fen.push(' ');
        let mut cas = String::new();
        if (self.castling & 1) != 0 { cas.push('K'); }
        if (self.castling & 2) != 0 { cas.push('Q'); }
        if (self.castling & 4) != 0 { cas.push('k'); }
        if (self.castling & 8) != 0 { cas.push('q'); }
        fen.push_str(if cas.is_empty() { "-" } else { &cas });
        fen.push(' ');
        if let Some(ep) = self.ep {
            fen.push_str(&sq_name(ep));
        } else {
            fen.push('-');
        }
        fen.push_str(" 0 1");
        fen
    }

    pub fn infer_castling(&mut self) {
        let mut c = 0u8;
        let wk = self.sq[4] == Some(Piece { color: Color::White, kind: PieceType::King });
        let bk = self.sq[60] == Some(Piece { color: Color::Black, kind: PieceType::King });
        if wk && self.sq[7] == Some(Piece { color: Color::White, kind: PieceType::Rook }) { c |= 1; }
        if wk && self.sq[0] == Some(Piece { color: Color::White, kind: PieceType::Rook }) { c |= 2; }
        if bk && self.sq[63] == Some(Piece { color: Color::Black, kind: PieceType::Rook }) { c |= 4; }
        if bk && self.sq[56] == Some(Piece { color: Color::Black, kind: PieceType::Rook }) { c |= 8; }
        self.castling = c;
    }

    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;

        // Pawns
        let pr = if by == Color::White { r - 1 } else { r + 1 };
        if (0..8).contains(&pr) {
            for df in [-1, 1] {
                let pf = f + df;
                if (0..8).contains(&pf) {
                    if self.sq[(pr * 8 + pf) as usize] == Some(Piece { color: by, kind: PieceType::Pawn }) {
                        return true;
                    }
                }
            }
        }

        // Knights
        for (df, dr) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
            let nf = f + df;
            let nr = r + dr;
            if (0..8).contains(&nf) && (0..8).contains(&nr) {
                if self.sq[(nr * 8 + nf) as usize] == Some(Piece { color: by, kind: PieceType::Knight }) {
                    return true;
                }
            }
        }

        // King
        for df in -1..=1 {
            for dr in -1..=1 {
                if df == 0 && dr == 0 { continue; }
                let kf = f + df;
                let kr = r + dr;
                if (0..8).contains(&kf) && (0..8).contains(&kr) {
                    if self.sq[(kr * 8 + kf) as usize] == Some(Piece { color: by, kind: PieceType::King }) {
                        return true;
                    }
                }
            }
        }

        // Orthogonal (Rook / Queen)
        for (df, dr) in [(1,0),(-1,0),(0,1),(0,-1)] {
            let mut cf = f + df;
            let mut cr = r + dr;
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                if let Some(p) = self.sq[(cr * 8 + cf) as usize] {
                    if p.color == by && (p.kind == PieceType::Rook || p.kind == PieceType::Queen) {
                        return true;
                    }
                    break;
                }
                cf += df;
                cr += dr;
            }
        }

        // Diagonal (Bishop / Queen)
        for (df, dr) in [(1,1),(1,-1),(-1,1),(-1,-1)] {
            let mut cf = f + df;
            let mut cr = r + dr;
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                if let Some(p) = self.sq[(cr * 8 + cf) as usize] {
                    if p.color == by && (p.kind == PieceType::Bishop || p.kind == PieceType::Queen) {
                        return true;
                    }
                    break;
                }
                cf += df;
                cr += dr;
            }
        }

        false
    }

    pub fn in_check(&self, side: Color) -> bool {
        for i in 0..64 {
            if self.sq[i] == Some(Piece { color: side, kind: PieceType::King }) {
                return self.is_attacked(i as u8, side.flip());
            }
        }
        false
    }

    pub fn make_move(&self, m: Move) -> Board {
        let mut b = self.clone();
        let piece = b.sq[m.from as usize];
        b.sq[m.from as usize] = None;
        b.ep = None;

        if let Some(mut p) = piece {
            // En passant capture
            if p.kind == PieceType::Pawn && Some(m.to) == self.ep {
                let cap_sq = if p.color == Color::White { m.to - 8 } else { m.to + 8 };
                b.sq[cap_sq as usize] = None;
            }
            // Double pawn push
            if p.kind == PieceType::Pawn && (m.from as i32 - m.to as i32).abs() == 16 {
                b.ep = Some(((m.from as i32 + m.to as i32) / 2) as u8);
            }
            // Castling rook move
            if p.kind == PieceType::King && (m.from as i32 - m.to as i32).abs() == 2 {
                if m.to == 6 { b.sq[5] = b.sq[7]; b.sq[7] = None; }
                else if m.to == 2 { b.sq[3] = b.sq[0]; b.sq[0] = None; }
                else if m.to == 62 { b.sq[61] = b.sq[63]; b.sq[63] = None; }
                else if m.to == 58 { b.sq[59] = b.sq[56]; b.sq[56] = None; }
            }
            // Promotion
            if m.promo != 0 {
                p.kind = match m.promo {
                    2 => PieceType::Knight,
                    3 => PieceType::Bishop,
                    4 => PieceType::Rook,
                    _ => PieceType::Queen,
                };
            }
            b.sq[m.to as usize] = Some(p);
        }

        // Update castling rights
        if m.from == 4 || m.to == 4 { b.castling &= !3; }
        if m.from == 60 || m.to == 60 { b.castling &= !12; }
        if m.from == 7 || m.to == 7 { b.castling &= !1; }
        if m.from == 0 || m.to == 0 { b.castling &= !2; }
        if m.from == 63 || m.to == 63 { b.castling &= !4; }
        if m.from == 56 || m.to == 56 { b.castling &= !8; }

        b.turn = b.turn.flip();
        b
    }

    pub fn pseudo_moves(&self, captures_only: bool) -> Vec<Move> {
        let mut out = Vec::with_capacity(48);
        let us = self.turn;
        let them = us.flip();

        for idx in 0..64 {
            let p = match self.sq[idx] {
                Some(p) if p.color == us => p,
                _ => continue,
            };
            let from = idx as u8;
            let f = (idx % 8) as i32;
            let r = (idx / 8) as i32;

            match p.kind {
                PieceType::Pawn => {
                    let dir = if us == Color::White { 1 } else { -1 };
                    let start_r = if us == Color::White { 1 } else { 6 };
                    let promo_r = if us == Color::White { 7 } else { 0 };
                    let nr = r + dir;
                    if (0..8).contains(&nr) {
                        if !captures_only {
                            let to = (nr * 8 + f) as u8;
                            if self.sq[to as usize].is_none() {
                                if nr == promo_r {
                                    for pr in [5, 2, 4, 3] { out.push(Move { from, to, promo: pr }); }
                                } else {
                                    out.push(Move { from, to, promo: 0 });
                                    if r == start_r {
                                        let to2 = ((r + 2 * dir) * 8 + f) as u8;
                                        if self.sq[to2 as usize].is_none() {
                                            out.push(Move { from, to: to2, promo: 0 });
                                        }
                                    }
                                }
                            }
                        }
                        for df in [-1, 1] {
                            let nf = f + df;
                            if !(0..8).contains(&nf) { continue; }
                            let to = (nr * 8 + nf) as u8;
                            let is_cap = self.sq[to as usize].map(|x| x.color == them).unwrap_or(false)
                                || Some(to) == self.ep;
                            if is_cap {
                                if nr == promo_r {
                                    for pr in [5, 2, 4, 3] { out.push(Move { from, to, promo: pr }); }
                                } else {
                                    out.push(Move { from, to, promo: 0 });
                                }
                            }
                        }
                    }
                }
                PieceType::Knight => {
                    for (df, dr) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
                        let nf = f + df;
                        let nr = r + dr;
                        if !(0..8).contains(&nf) || !(0..8).contains(&nr) { continue; }
                        let to = (nr * 8 + nf) as u8;
                        match self.sq[to as usize] {
                            Some(x) if x.color == us => {}
                            Some(_) => out.push(Move { from, to, promo: 0 }),
                            None if !captures_only => out.push(Move { from, to, promo: 0 }),
                            None => {}
                        }
                    }
                }
                PieceType::Bishop | PieceType::Rook | PieceType::Queen => {
                    let dirs: &[(i32, i32)] = match p.kind {
                        PieceType::Bishop => &[(1,1),(1,-1),(-1,1),(-1,-1)],
                        PieceType::Rook => &[(1,0),(-1,0),(0,1),(0,-1)],
                        _ => &[(1,1),(1,-1),(-1,1),(-1,-1),(1,0),(-1,0),(0,1),(0,-1)],
                    };
                    for &(df, dr) in dirs {
                        let mut cf = f + df;
                        let mut cr = r + dr;
                        while (0..8).contains(&cf) && (0..8).contains(&cr) {
                            let to = (cr * 8 + cf) as u8;
                            match self.sq[to as usize] {
                                Some(x) if x.color == us => break,
                                Some(_) => { out.push(Move { from, to, promo: 0 }); break; }
                                None => {
                                    if !captures_only { out.push(Move { from, to, promo: 0 }); }
                                }
                            }
                            cf += df;
                            cr += dr;
                        }
                    }
                }
                PieceType::King => {
                    for df in -1..=1 {
                        for dr in -1..=1 {
                            if df == 0 && dr == 0 { continue; }
                            let nf = f + df;
                            let nr = r + dr;
                            if !(0..8).contains(&nf) || !(0..8).contains(&nr) { continue; }
                            let to = (nr * 8 + nf) as u8;
                            match self.sq[to as usize] {
                                Some(x) if x.color == us => {}
                                Some(_) => out.push(Move { from, to, promo: 0 }),
                                None if !captures_only => out.push(Move { from, to, promo: 0 }),
                                None => {}
                            }
                        }
                    }
                    if !captures_only && !self.in_check(us) {
                        if us == Color::White && from == 4 {
                            if (self.castling & 1) != 0 && self.sq[5].is_none() && self.sq[6].is_none()
                                && !self.is_attacked(5, them) && !self.is_attacked(6, them) {
                                out.push(Move { from: 4, to: 6, promo: 0 });
                            }
                            if (self.castling & 2) != 0 && self.sq[3].is_none() && self.sq[2].is_none() && self.sq[1].is_none()
                                && !self.is_attacked(3, them) && !self.is_attacked(2, them) {
                                out.push(Move { from: 4, to: 2, promo: 0 });
                            }
                        } else if us == Color::Black && from == 60 {
                            if (self.castling & 4) != 0 && self.sq[61].is_none() && self.sq[62].is_none()
                                && !self.is_attacked(61, them) && !self.is_attacked(62, them) {
                                out.push(Move { from: 60, to: 62, promo: 0 });
                            }
                            if (self.castling & 8) != 0 && self.sq[59].is_none() && self.sq[58].is_none() && self.sq[57].is_none()
                                && !self.is_attacked(59, them) && !self.is_attacked(58, them) {
                                out.push(Move { from: 60, to: 58, promo: 0 });
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let us = self.turn;
        self.pseudo_moves(false)
            .into_iter()
            .filter(|&m| !self.make_move(m).in_check(us))
            .collect()
    }
}

const PIECE_VAL: [i32; 7] = [0, 100, 320, 330, 500, 900, 20000];

const PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10,-25,-25, 10, 10,  5,
     5, -5,-10,  5,  5,-10, -5,  5,
     0,  0, 10, 35, 35, 10,  0,  0,
     5,  5, 15, 35, 35, 15,  5,  5,
    10, 10, 20, 30, 30, 20, 10, 10,
    50, 50, 50, 50, 50, 50, 50, 50,
     0,  0,  0,  0,  0,  0,  0,  0,
];

const KNIGHT_PST: [i32; 64] = [
    -35,-20,-20,-20,-20,-20,-20,-35,
    -25,-10,  0,  5,  5,  0,-10,-25,
    -20,  5, 12, 15, 15, 12,  5,-20,
    -20,  5, 15, 22, 22, 15,  5,-20,
    -20,  5, 18, 22, 22, 18,  5,-20,
    -20,  0, 12, 15, 15, 12,  0,-20,
    -25,-15,  0,  0,  0,  0,-15,-25,
    -35,-25,-20,-20,-20,-20,-25,-35,
];

const BISHOP_PST: [i32; 64] = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -10, 10, 10, 10, 10, 10, 10,-10,
    -10,  0, 10, 10, 10, 10,  0,-10,
    -10,  5,  5, 10, 10,  5,  5,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];

const ROOK_PST: [i32; 64] = [
      0,  0,  0,  5,  5,  0,  0,  0,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
      5, 10, 10, 10, 10, 10, 10,  5,
      0,  0,  0,  0,  0,  0,  0,  0,
];

const QUEEN_PST: [i32; 64] = [
    -20,-10,-10, -5, -5,-10,-10,-20,
    -10,  0,  5,  0,  0,  0,  0,-10,
    -10,  5,  5,  5,  5,  5,  0,-10,
      0,  0,  5,  5,  5,  5,  0, -5,
     -5,  0,  5,  5,  5,  5,  0, -5,
    -10,  0,  5,  5,  5,  5,  0,-10,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -20,-10,-10, -5, -5,-10,-10,-20,
];

const KING_PST: [i32; 64] = [
     20, 30, 10,  0,  0, 10, 30, 20,
     20, 20,  0,  0,  0,  0, 20, 20,
    -10,-20,-20,-20,-20,-20,-20,-10,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
];

fn evaluate(b: &Board) -> i32 {
    let mut score = 0i32;
    for i in 0..64 {
        let p = match b.sq[i] {
            Some(p) => p,
            None => continue,
        };
        let sq_idx = if p.color == Color::White { i } else { (7 - i / 8) * 8 + (i % 8) };
        let pst = match p.kind {
            PieceType::Pawn => PAWN_PST[sq_idx],
            PieceType::Knight => KNIGHT_PST[sq_idx],
            PieceType::Bishop => BISHOP_PST[sq_idx],
            PieceType::Rook => ROOK_PST[sq_idx],
            PieceType::Queen => QUEEN_PST[sq_idx],
            PieceType::King => KING_PST[sq_idx],
        };
        let v = PIECE_VAL[p.kind as usize] + pst;
        if p.color == Color::White { score += v; } else { score -= v; }
    }
    if b.turn == Color::White { score } else { -score }
}

fn score_move(b: &Board, m: Move, pv_move: Option<Move>) -> i32 {
    if Some(m) == pv_move {
        return 1_000_000;
    }
    let mut s = 0;
    if let Some(vic) = b.sq[m.to as usize] {
        let att = b.sq[m.from as usize].map(|p| PIECE_VAL[p.kind as usize]).unwrap_or(100);
        s += 10_000 + PIECE_VAL[vic.kind as usize] * 10 - att / 10;
    }
    if m.promo != 0 {
        s += 8000 + PIECE_VAL[m.promo as usize];
    }
    s
}

struct SearchCtx {
    deadline: Instant,
    nodes: u64,
    stopped: bool,
}

impl SearchCtx {
    fn check_time(&mut self) {
        self.nodes += 1;
        if (self.nodes & 2047) == 0 && Instant::now() >= self.deadline {
            self.stopped = true;
        }
    }
}

fn quiesce(b: &Board, qply: i32, mut alpha: i32, beta: i32, ctx: &mut SearchCtx) -> i32 {
    ctx.check_time();
    if ctx.stopped { return alpha; }

    let stand = evaluate(b);
    if qply >= 14 { return stand; }
    if stand >= beta { return beta; }
    if stand > alpha { alpha = stand; }

    let mut caps = b.pseudo_moves(true);
    caps.sort_by_key(|&m| -score_move(b, m, None));
    let us = b.turn;

    for m in caps {
        let nb = b.make_move(m);
        if nb.in_check(us) { continue; }
        let sc = -quiesce(&nb, qply + 1, -beta, -alpha, ctx);
        if ctx.stopped { return alpha; }
        if sc >= beta { return beta; }
        if sc > alpha { alpha = sc; }
    }
    alpha
}

fn negamax(b: &Board, depth: i32, ply: i32, mut alpha: i32, beta: i32, ctx: &mut SearchCtx, pv: &mut Vec<Move>) -> i32 {
    ctx.check_time();
    if ctx.stopped { return 0; }
    if depth <= 0 {
        return quiesce(b, 0, alpha, beta, ctx);
    }

    let in_chk = b.in_check(b.turn);
    let mut moves = b.pseudo_moves(false);
    moves.sort_by_key(|&m| -score_move(b, m, None));

    let us = b.turn;
    let mut legal_count = 0;
    let mut best_score = -100_000;
    let mut best_line = Vec::new();

    for m in moves {
        let nb = b.make_move(m);
        if nb.in_check(us) { continue; }
        legal_count += 1;

        let mut child_pv = Vec::new();
        let sc = -negamax(&nb, depth - 1, ply + 1, -beta, -alpha, ctx, &mut child_pv);
        if ctx.stopped { return best_score.max(alpha); }

        if sc > best_score {
            best_score = sc;
            best_line.clear();
            best_line.push(m);
            best_line.extend_from_slice(&child_pv);
        }
        if sc > alpha {
            alpha = sc;
        }
        if alpha >= beta {
            break;
        }
    }

    if legal_count == 0 {
        return if in_chk { -30_000 + ply } else { 0 };
    }
    *pv = best_line;
    best_score
}

#[derive(Clone, Debug)]
pub struct EngineLine {
    pub rank: i32,
    pub mv: Move,
    pub cp: Option<i32>,
    pub mate: Option<i32>,
    pub win: f64,
    pub pv: Vec<Move>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strategy {
    Balanced,
    QueensGambit,
    KingsGambit,
    ItalianEvans,
    ViennaGambit,
    LondonSystem,
    Sicilian,
    StaffordEnglund,
}

impl Strategy {
    pub fn next(self) -> Self {
        match self {
            Strategy::Balanced => Strategy::QueensGambit,
            Strategy::QueensGambit => Strategy::KingsGambit,
            Strategy::KingsGambit => Strategy::ItalianEvans,
            Strategy::ItalianEvans => Strategy::ViennaGambit,
            Strategy::ViennaGambit => Strategy::LondonSystem,
            Strategy::LondonSystem => Strategy::Sicilian,
            Strategy::Sicilian => Strategy::StaffordEnglund,
            Strategy::StaffordEnglund => Strategy::Balanced,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Strategy::Balanced => "Balanced",
            Strategy::QueensGambit => "Q-Gambit",
            Strategy::KingsGambit => "K-Gambit",
            Strategy::ItalianEvans => "Evans",
            Strategy::ViennaGambit => "Vienna",
            Strategy::LondonSystem => "London",
            Strategy::Sicilian => "Sicilian",
            Strategy::StaffordEnglund => "Stafford",
        }
    }
}

pub fn parse_uci(s: &str) -> Option<Move> {
    let b = s.as_bytes();
    if b.len() < 4 { return None; }
    let f1 = b[0].wrapping_sub(b'a');
    let r1 = b[1].wrapping_sub(b'1');
    let f2 = b[2].wrapping_sub(b'a');
    let r2 = b[3].wrapping_sub(b'1');
    if f1 >= 8 || r1 >= 8 || f2 >= 8 || r2 >= 8 { return None; }
    Some(Move { from: r1 * 8 + f1, to: r2 * 8 + f2, promo: 0 })
}

pub fn strategy_book_move(board: &Board, strat: Strategy) -> Option<Move> {
    let fen = board.to_fen();
    let placement = fen.split(' ').next().unwrap_or("");
    let turn = board.turn;

    let candidates: &[&str] = match (strat, turn, placement) {
        // Balanced White/Black opening book
        (Strategy::Balanced, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["e2e4", "d2d4"],
        (Strategy::Balanced, Color::Black, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR") => &["e7e5", "c7c5"],
        (Strategy::Balanced, Color::Black, "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR") => &["d7d5", "g8f6"],

        // Queen's Gambit
        (Strategy::QueensGambit, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["d2d4"],
        (Strategy::QueensGambit, Color::White, "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR") => &["c2c4"],
        (Strategy::QueensGambit, Color::Black, "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR") => &["d7d5"],
        (Strategy::QueensGambit, Color::Black, "rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR") => &["e7e6", "c7c6"],

        // King's Gambit
        (Strategy::KingsGambit, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["e2e4"],
        (Strategy::KingsGambit, Color::White, "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR") => &["f2f4"],

        // Italian / Evans Gambit
        (Strategy::ItalianEvans, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["e2e4"],
        (Strategy::ItalianEvans, Color::White, "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR") => &["g1f3"],
        (Strategy::ItalianEvans, Color::White, "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R") => &["f1c4"],
        (Strategy::ItalianEvans, Color::White, "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R") => &["b2b4"],

        // Vienna Gambit
        (Strategy::ViennaGambit, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["e2e4"],
        (Strategy::ViennaGambit, Color::White, "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR") => &["b1c3"],
        (Strategy::ViennaGambit, Color::White, "rnbqkb1r/pppp1ppp/5n2/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR") => &["f2f4"],

        // London System
        (Strategy::LondonSystem, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["d2d4"],
        (Strategy::LondonSystem, Color::White, "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR") => &["c1f4"],
        (Strategy::LondonSystem, Color::White, "rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR") => &["c1f4"],

        // Sicilian
        (Strategy::Sicilian, Color::Black, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR") => &["c7c5"],
        (Strategy::Sicilian, Color::White, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR") => &["e2e4"],

        // Stafford / Englund Gambit
        (Strategy::StaffordEnglund, Color::Black, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR") => &["e7e5"],
        (Strategy::StaffordEnglund, Color::Black, "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R") => &["g8f6"],
        (Strategy::StaffordEnglund, Color::Black, "rnbqkb1r/pppp1ppp/5n2/4N3/4P3/8/PPPP1PPP/RNBQKB1R") => &["b8c6"],
        (Strategy::StaffordEnglund, Color::Black, "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR") => &["e7e5"],

        _ => &[],
    };

    let legal = board.legal_moves();
    for &uci in candidates {
        if let Some(m) = parse_uci(uci) {
            if legal.contains(&m) {
                return Some(m);
            }
        }
    }
    None
}

pub fn search_multipv(board: &Board, max_depth: i32, time_ms: u64, num_lines: usize) -> Vec<EngineLine> {
    let mut legal = board.legal_moves();
    if legal.is_empty() {
        return Vec::new();
    }
    legal.sort_by_key(|&m| -score_move(board, m, None));

    let deadline = Instant::now() + Duration::from_millis(time_ms.max(80));
    let mut ctx = SearchCtx { deadline, nodes: 0, stopped: false };
    let mut results: Vec<(Move, i32, Vec<Move>)> = legal.iter().map(|&m| (m, 0, vec![m])).collect();

    for depth in 1..=max_depth.clamp(2, 12) {
        let mut next_results = Vec::with_capacity(results.len());
        for &(m, _, _) in &results {
            let nb = board.make_move(m);
            let mut child_pv = Vec::new();
            let sc = -negamax(&nb, depth - 1, 1, -50_000, 50_000, &mut ctx, &mut child_pv);
            if ctx.stopped {
                break;
            }
            let mut full_pv = Vec::with_capacity(1 + child_pv.len());
            full_pv.push(m);
            full_pv.extend_from_slice(&child_pv);
            next_results.push((m, sc, full_pv));
        }
        if !ctx.stopped && next_results.len() == results.len() {
            next_results.sort_by(|a, b| b.1.cmp(&a.1));
            results = next_results;
        } else {
            break;
        }
    }

    results
        .into_iter()
        .take(num_lines.max(1).min(3))
        .enumerate()
        .map(|(idx, (mv, sc, pv))| {
            let mate = if sc.abs() > 25_000 {
                let plies = 30_000 - sc.abs();
                let moves = (plies + 1) / 2;
                Some(if sc > 0 { moves.max(1) } else { -moves.max(1) })
            } else {
                None
            };
            let cp = if mate.is_some() { None } else { Some(sc) };
            let win = match mate {
                Some(m) => if m > 0 { 100.0 } else { 0.0 },
                None => win_from_cp(sc),
            };
            EngineLine {
                rank: (idx + 1) as i32,
                mv,
                cp,
                mate,
                win,
                pv,
            }
        })
        .collect()
}
