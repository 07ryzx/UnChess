use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    #[inline]
    pub fn flip(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceKind {
    Pawn = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
    King = 5,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promo: u8, // 0 none, 1=N, 2=B, 3=R, 4=Q
}

impl Move {
    #[allow(dead_code)]
    pub fn uci(self) -> String {
        let mut s = String::with_capacity(5);
        s.push_str(&sq_name(self.from));
        s.push_str(&sq_name(self.to));
        match self.promo {
            1 => s.push('n'),
            2 => s.push('b'),
            3 => s.push('r'),
            4 => s.push('q'),
            _ => {}
        }
        s
    }

    pub fn from_uci(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() < 4 { return None; }
        let f0 = b[0].wrapping_sub(b'a');
        let r0 = b[1].wrapping_sub(b'1');
        let f1 = b[2].wrapping_sub(b'a');
        let r1 = b[3].wrapping_sub(b'1');
        if f0 > 7 || r0 > 7 || f1 > 7 || r1 > 7 { return None; }
        let promo = match b.get(4).copied() {
            Some(b'n') | Some(b'N') => 1,
            Some(b'b') | Some(b'B') => 2,
            Some(b'r') | Some(b'R') => 3,
            Some(b'q') | Some(b'Q') => 4,
            _ => 0,
        };
        Some(Self { from: r0 * 8 + f0, to: r1 * 8 + f1, promo })
    }
}

pub fn sq_name(sq: u8) -> String {
    let f = (sq % 8) + b'a';
    let r = (sq / 8) + b'1';
    format!("{}{}", f as char, r as char)
}

#[derive(Clone, PartialEq, Eq)]
pub struct Position {
    pub sq: [Option<Piece>; 64],
    pub turn: Color,
    pub castling: u8, // 1=K, 2=Q, 4=k, 8=q
    pub ep: Option<u8>,
}

impl Default for Position {
    fn default() -> Self {
        Self { sq: [None; 64], turn: Color::White, castling: 0, ep: None }
    }
}

const VAL: [i32; 6] = [100, 320, 330, 500, 900, 20000];

const PST_PAWN: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10,-25,-25, 10, 10,  5,
     5, -5,-10,  0,  0,-10, -5,  5,
     0,  0,  0, 22, 22,  0,  0,  0,
     5,  5, 10, 26, 26, 10,  5,  5,
    10, 10, 20, 30, 30, 20, 10, 10,
    50, 50, 50, 50, 50, 50, 50, 50,
     0,  0,  0,  0,  0,  0,  0,  0,
];

const PST_KNIGHT: [i32; 64] = [
    -50,-40,-30,-30,-30,-30,-40,-50,
    -40,-20,  0,  5,  5,  0,-20,-40,
    -30,  5, 12, 16, 16, 12,  5,-30,
    -30,  0, 16, 22, 22, 16,  0,-30,
    -30,  5, 16, 22, 22, 16,  5,-30,
    -30,  0, 12, 16, 16, 12,  0,-30,
    -40,-20,  0,  0,  0,  0,-20,-40,
    -50,-40,-30,-30,-30,-30,-40,-50,
];

const PST_BISHOP: [i32; 64] = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -10, 10, 10, 12, 12, 10, 10,-10,
    -10,  0, 12, 14, 14, 12,  0,-10,
    -10,  5,  8, 12, 12,  8,  5,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];

const PST_ROOK: [i32; 64] = [
     0,  0,  0,  5,  5,  0,  0,  0,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     5, 10, 10, 10, 10, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];

const PST_KING: [i32; 64] = [
     20, 30, 10,  0,  0, 10, 30, 20,
     20, 20,  0,  0,  0,  0, 20, 20,
    -10,-20,-20,-20,-20,-20,-20,-10,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
];

pub fn win_from_cp(cp: i32) -> f64 {
    let p = 50.0 + 50.0 * (2.0 / (1.0 + (-0.00368208 * (cp as f64)).exp()) - 1.0);
    p.clamp(0.0, 100.0)
}

pub fn format_eval(cp: Option<i32>, mate: Option<i32>) -> String {
    if let Some(m) = mate {
        return if m > 0 { format!("M{m}") } else { format!("-M{}", -m) };
    }
    let c = cp.unwrap_or(0) as f64 / 100.0;
    if c > 0.05 { format!("+{c:.2}") } else { format!("{c:.2}") }
}

impl Position {
    pub fn from_fen(fen: &str) -> Option<Self> {
        let mut parts = fen.split_whitespace();
        let placement = parts.next()?;
        let turn_str = parts.next().unwrap_or("w");
        let cas_str = parts.next().unwrap_or("-");
        let ep_str = parts.next().unwrap_or("-");
        let mut b = Position::default();
        let mut r = 7i32;
        let mut f = 0i32;
        for ch in placement.chars() {
            if ch == '/' {
                r -= 1;
                f = 0;
                if r < 0 { return None; }
            } else if let Some(d) = ch.to_digit(10) {
                f += d as i32;
            } else {
                if f < 0 || f > 7 || r < 0 || r > 7 { return None; }
                let color = if ch.is_ascii_uppercase() { Color::White } else { Color::Black };
                let kind = match ch.to_ascii_lowercase() {
                    'p' => PieceKind::Pawn,
                    'n' => PieceKind::Knight,
                    'b' => PieceKind::Bishop,
                    'r' => PieceKind::Rook,
                    'q' => PieceKind::Queen,
                    'k' => PieceKind::King,
                    _ => return None,
                };
                b.sq[(r * 8 + f) as usize] = Some(Piece { color, kind });
                f += 1;
            }
        }
        b.turn = if turn_str == "b" { Color::Black } else { Color::White };
        if cas_str == "-" {
            let wk = b.sq[4] == Some(Piece { color: Color::White, kind: PieceKind::King });
            let bk = b.sq[60] == Some(Piece { color: Color::Black, kind: PieceKind::King });
            let mut c = 0u8;
            if wk && b.sq[7] == Some(Piece { color: Color::White, kind: PieceKind::Rook }) { c |= 1; }
            if wk && b.sq[0] == Some(Piece { color: Color::White, kind: PieceKind::Rook }) { c |= 2; }
            if bk && b.sq[63] == Some(Piece { color: Color::Black, kind: PieceKind::Rook }) { c |= 4; }
            if bk && b.sq[56] == Some(Piece { color: Color::Black, kind: PieceKind::Rook }) { c |= 8; }
            b.castling = c;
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
        let mut s = String::new();
        for r in (0..8).rev() {
            let mut empty = 0;
            for f in 0..8 {
                match self.sq[r * 8 + f] {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 { s.push(char::from_digit(empty, 10).unwrap()); empty = 0; }
                        let ch = match p.kind {
                            PieceKind::Pawn => 'p',
                            PieceKind::Knight => 'n',
                            PieceKind::Bishop => 'b',
                            PieceKind::Rook => 'r',
                            PieceKind::Queen => 'q',
                            PieceKind::King => 'k',
                        };
                        s.push(if p.color == Color::White { ch.to_ascii_uppercase() } else { ch });
                    }
                }
            }
            if empty > 0 { s.push(char::from_digit(empty, 10).unwrap()); }
            if r > 0 { s.push('/'); }
        }
        s.push(' ');
        s.push(if self.turn == Color::White { 'w' } else { 'b' });
        s.push(' ');
        let mut cas = String::new();
        if (self.castling & 1) != 0 { cas.push('K'); }
        if (self.castling & 2) != 0 { cas.push('Q'); }
        if (self.castling & 4) != 0 { cas.push('k'); }
        if (self.castling & 8) != 0 { cas.push('q'); }
        s.push_str(if cas.is_empty() { "-" } else { &cas });
        s.push(' ');
        if let Some(ep) = self.ep { s.push_str(&sq_name(ep)); } else { s.push('-'); }
        s.push_str(" 0 1");
        s
    }

    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64 ^ ((self.turn as u64) << 56) ^ (self.castling as u64);
        for (i, cell) in self.sq.iter().enumerate() {
            if let Some(p) = cell {
                let k = ((p.color as u64) * 6 + (p.kind as u64) + 1) * (i as u64 + 7);
                h ^= k;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
        h
    }

    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let r = (sq / 8) as i32;
        let f = (sq % 8) as i32;
        let pr = if by == Color::White { r - 1 } else { r + 1 };
        if (0..8).contains(&pr) {
            for df in [-1, 1] {
                let pf = f + df;
                if (0..8).contains(&pf) {
                    if self.sq[(pr * 8 + pf) as usize] == Some(Piece { color: by, kind: PieceKind::Pawn }) {
                        return true;
                    }
                }
            }
        }
        for (dr, df) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
            let nr = r + dr;
            let nf = f + df;
            if (0..8).contains(&nr) && (0..8).contains(&nf) {
                if self.sq[(nr * 8 + nf) as usize] == Some(Piece { color: by, kind: PieceKind::Knight }) {
                    return true;
                }
            }
        }
        for dr in -1..=1 {
            for df in -1..=1 {
                if dr == 0 && df == 0 { continue; }
                let nr = r + dr;
                let nf = f + df;
                if (0..8).contains(&nr) && (0..8).contains(&nf) {
                    if self.sq[(nr * 8 + nf) as usize] == Some(Piece { color: by, kind: PieceKind::King }) {
                        return true;
                    }
                }
            }
        }
        for (dr, df) in [(-1,-1),(-1,1),(1,-1),(1,1)] {
            let mut nr = r + dr;
            let mut nf = f + df;
            while (0..8).contains(&nr) && (0..8).contains(&nf) {
                if let Some(p) = self.sq[(nr * 8 + nf) as usize] {
                    if p.color == by && (p.kind == PieceKind::Bishop || p.kind == PieceKind::Queen) {
                        return true;
                    }
                    break;
                }
                nr += dr;
                nf += df;
            }
        }
        for (dr, df) in [(-1,0),(1,0),(0,-1),(0,1)] {
            let mut nr = r + dr;
            let mut nf = f + df;
            while (0..8).contains(&nr) && (0..8).contains(&nf) {
                if let Some(p) = self.sq[(nr * 8 + nf) as usize] {
                    if p.color == by && (p.kind == PieceKind::Rook || p.kind == PieceKind::Queen) {
                        return true;
                    }
                    break;
                }
                nr += dr;
                nf += df;
            }
        }
        false
    }

    pub fn in_check(&self, side: Color) -> bool {
        let mut ksq = None;
        for i in 0..64 {
            if self.sq[i] == Some(Piece { color: side, kind: PieceKind::King }) {
                ksq = Some(i as u8);
                break;
            }
        }
        match ksq {
            Some(s) => self.is_attacked(s, side.flip()),
            None => false,
        }
    }

    pub fn make_move(&self, m: Move) -> Self {
        let mut n = self.clone();
        let moved = n.sq[m.from as usize].take();
        n.ep = None;
        if let Some(mut p) = moved {
            if p.kind == PieceKind::Pawn {
                let df = (m.to % 8) as i32 - (m.from % 8) as i32;
                if df != 0 && n.sq[m.to as usize].is_none() {
                    let cap_sq = if p.color == Color::White { m.to - 8 } else { m.to + 8 };
                    n.sq[cap_sq as usize] = None;
                }
                if (m.to as i32 - m.from as i32).abs() == 16 {
                    n.ep = Some(((m.from as i32 + m.to as i32) / 2) as u8);
                }
                if m.promo != 0 {
                    p.kind = match m.promo {
                        1 => PieceKind::Knight,
                        2 => PieceKind::Bishop,
                        3 => PieceKind::Rook,
                        _ => PieceKind::Queen,
                    };
                }
            }
            if p.kind == PieceKind::King {
                if p.color == Color::White { n.castling &= !3; } else { n.castling &= !12; }
                let diff = (m.to as i32) - (m.from as i32);
                if diff == 2 {
                    let r = n.sq[(m.from + 3) as usize].take();
                    n.sq[(m.from + 1) as usize] = r;
                } else if diff == -2 {
                    let r = n.sq[(m.from - 4) as usize].take();
                    n.sq[(m.from - 1) as usize] = r;
                }
            }
            if m.from == 0 || m.to == 0 { n.castling &= !2; }
            if m.from == 7 || m.to == 7 { n.castling &= !1; }
            if m.from == 56 || m.to == 56 { n.castling &= !8; }
            if m.from == 63 || m.to == 63 { n.castling &= !4; }
            n.sq[m.to as usize] = Some(p);
        }
        n.turn = self.turn.flip();
        n
    }

    pub fn pseudo_moves(&self, caps_only: bool) -> Vec<Move> {
        let mut out = Vec::with_capacity(48);
        let us = self.turn;
        let them = us.flip();
        for sq in 0..64u8 {
            let Some(p) = self.sq[sq as usize] else { continue; };
            if p.color != us { continue; }
            let r = (sq / 8) as i32;
            let f = (sq % 8) as i32;
            match p.kind {
                PieceKind::Pawn => {
                    let dir = if us == Color::White { 1 } else { -1 };
                    let start_r = if us == Color::White { 1 } else { 6 };
                    let promo_r = if us == Color::White { 7 } else { 0 };
                    let nr = r + dir;
                    if (0..8).contains(&nr) {
                        let fwd = (nr * 8 + f) as u8;
                        if !caps_only && self.sq[fwd as usize].is_none() {
                            if nr == promo_r {
                                for pr in [4, 1, 3, 2] { out.push(Move { from: sq, to: fwd, promo: pr }); }
                            } else {
                                out.push(Move { from: sq, to: fwd, promo: 0 });
                                if r == start_r {
                                    let fwd2 = ((r + dir * 2) * 8 + f) as u8;
                                    if self.sq[fwd2 as usize].is_none() {
                                        out.push(Move { from: sq, to: fwd2, promo: 0 });
                                    }
                                }
                            }
                        }
                        for df in [-1, 1] {
                            let nf = f + df;
                            if (0..8).contains(&nf) {
                                let to = (nr * 8 + nf) as u8;
                                let is_cap = self.sq[to as usize].map(|x| x.color == them).unwrap_or(false)
                                    || self.ep == Some(to);
                                if is_cap {
                                    if nr == promo_r {
                                        for pr in [4, 1, 3, 2] { out.push(Move { from: sq, to, promo: pr }); }
                                    } else {
                                        out.push(Move { from: sq, to, promo: 0 });
                                    }
                                }
                            }
                        }
                    }
                }
                PieceKind::Knight => {
                    for (dr, df) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
                        let nr = r + dr;
                        let nf = f + df;
                        if (0..8).contains(&nr) && (0..8).contains(&nf) {
                            let to = (nr * 8 + nf) as u8;
                            match self.sq[to as usize] {
                                None if !caps_only => out.push(Move { from: sq, to, promo: 0 }),
                                Some(x) if x.color == them => out.push(Move { from: sq, to, promo: 0 }),
                                _ => {}
                            }
                        }
                    }
                }
                PieceKind::Bishop | PieceKind::Rook | PieceKind::Queen => {
                    let dirs: &[(i32, i32)] = match p.kind {
                        PieceKind::Bishop => &[(-1,-1),(-1,1),(1,-1),(1,1)],
                        PieceKind::Rook => &[(-1,0),(1,0),(0,-1),(0,1)],
                        _ => &[(-1,-1),(-1,1),(1,-1),(1,1),(-1,0),(1,0),(0,-1),(0,1)],
                    };
                    for &(dr, df) in dirs {
                        let mut nr = r + dr;
                        let mut nf = f + df;
                        while (0..8).contains(&nr) && (0..8).contains(&nf) {
                            let to = (nr * 8 + nf) as u8;
                            match self.sq[to as usize] {
                                None => {
                                    if !caps_only { out.push(Move { from: sq, to, promo: 0 }); }
                                }
                                Some(x) => {
                                    if x.color == them { out.push(Move { from: sq, to, promo: 0 }); }
                                    break;
                                }
                            }
                            nr += dr;
                            nf += df;
                        }
                    }
                }
                PieceKind::King => {
                    for dr in -1..=1 {
                        for df in -1..=1 {
                            if dr == 0 && df == 0 { continue; }
                            let nr = r + dr;
                            let nf = f + df;
                            if (0..8).contains(&nr) && (0..8).contains(&nf) {
                                let to = (nr * 8 + nf) as u8;
                                match self.sq[to as usize] {
                                    None if !caps_only => out.push(Move { from: sq, to, promo: 0 }),
                                    Some(x) if x.color == them => out.push(Move { from: sq, to, promo: 0 }),
                                    _ => {}
                                }
                            }
                        }
                    }
                    if !caps_only && !self.in_check(us) {
                        if us == Color::White && sq == 4 {
                            if (self.castling & 1) != 0 && self.sq[5].is_none() && self.sq[6].is_none()
                                && !self.is_attacked(5, them) && !self.is_attacked(6, them)
                            {
                                out.push(Move { from: 4, to: 6, promo: 0 });
                            }
                            if (self.castling & 2) != 0 && self.sq[3].is_none() && self.sq[2].is_none() && self.sq[1].is_none()
                                && !self.is_attacked(3, them) && !self.is_attacked(2, them)
                            {
                                out.push(Move { from: 4, to: 2, promo: 0 });
                            }
                        } else if us == Color::Black && sq == 60 {
                            if (self.castling & 4) != 0 && self.sq[61].is_none() && self.sq[62].is_none()
                                && !self.is_attacked(61, them) && !self.is_attacked(62, them)
                            {
                                out.push(Move { from: 60, to: 62, promo: 0 });
                            }
                            if (self.castling & 8) != 0 && self.sq[59].is_none() && self.sq[58].is_none() && self.sq[57].is_none()
                                && !self.is_attacked(59, them) && !self.is_attacked(58, them)
                            {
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

    pub fn has_both_kings(&self) -> bool {
        let mut wk = false;
        let mut bk = false;
        for p in self.sq.iter().flatten() {
            if p.kind == PieceKind::King {
                if p.color == Color::White { wk = true; } else { bk = true; }
            }
        }
        wk && bk
    }

    pub fn has_non_pawn(&self, side: Color) -> bool {
        self.sq.iter().flatten().any(|p| p.color == side && p.kind != PieceKind::Pawn && p.kind != PieceKind::King)
    }

    pub fn eval(&self) -> i32 {
        let mut score = 0i32;
        let (mut wb, mut bb) = (0i32, 0i32);
        let mut wp_file = [0u8; 8];
        let mut bp_file = [0u8; 8];
        let mut wp_max_r = [0i32; 8];
        let mut bp_min_r = [7i32; 8];

        for i in 0..64 {
            let Some(p) = self.sq[i] else { continue; };
            let r = i / 8;
            let f = i % 8;
            if p.kind == PieceKind::Pawn {
                if p.color == Color::White {
                    wp_file[f] += 1;
                    if r as i32 > wp_max_r[f] { wp_max_r[f] = r as i32; }
                } else {
                    bp_file[f] += 1;
                    if (r as i32) < bp_min_r[f] { bp_min_r[f] = r as i32; }
                }
            } else if p.kind == PieceKind::Bishop {
                if p.color == Color::White { wb += 1; } else { bb += 1; }
            }
            let idx = if p.color == Color::White { r * 8 + f } else { (7 - r) * 8 + f };
            let pst = match p.kind {
                PieceKind::Pawn => PST_PAWN[idx],
                PieceKind::Knight => PST_KNIGHT[idx],
                PieceKind::Bishop => PST_BISHOP[idx],
                PieceKind::Rook => PST_ROOK[idx],
                PieceKind::Queen => (PST_BISHOP[idx] + PST_ROOK[idx]) / 2,
                PieceKind::King => PST_KING[idx],
            };
            let v = VAL[p.kind as usize] + pst;
            if p.color == Color::White { score += v; } else { score -= v; }
        }

        // Bishop pair bonus
        if wb >= 2 { score += 36; }
        if bb >= 2 { score -= 36; }

        // Doubled & isolated pawn penalties
        for f in 0..8 {
            if wp_file[f] > 1 { score -= 14 * (wp_file[f] as i32 - 1); }
            if bp_file[f] > 1 { score += 14 * (bp_file[f] as i32 - 1); }
            let w_iso = wp_file[f] > 0 && (f == 0 || wp_file[f - 1] == 0) && (f == 7 || wp_file[f + 1] == 0);
            let b_iso = bp_file[f] > 0 && (f == 0 || bp_file[f - 1] == 0) && (f == 7 || bp_file[f + 1] == 0);
            if w_iso { score -= 12 * wp_file[f] as i32; }
            if b_iso { score += 12 * bp_file[f] as i32; }
        }

        // Rook open / semi-open file & passed pawns
        for i in 0..64 {
            let Some(p) = self.sq[i] else { continue; };
            let r = (i / 8) as i32;
            let f = i % 8;
            if p.kind == PieceKind::Rook {
                if p.color == Color::White && wp_file[f] == 0 {
                    score += if bp_file[f] == 0 { 20 } else { 11 };
                } else if p.color == Color::Black && bp_file[f] == 0 {
                    score -= if wp_file[f] == 0 { 20 } else { 11 };
                }
            } else if p.kind == PieceKind::Pawn {
                if p.color == Color::White && r >= 3 {
                    let mut blocked = false;
                    for df in -1..=1i32 {
                        let nf = f as i32 + df;
                        if (0..8).contains(&nf) && bp_file[nf as usize] > 0 && bp_min_r[nf as usize] > r {
                            blocked = true;
                            break;
                        }
                    }
                    if !blocked { score += [0, 0, 0, 14, 28, 48, 80, 0][r as usize]; }
                } else if p.color == Color::Black && r <= 4 {
                    let mut blocked = false;
                    for df in -1..=1i32 {
                        let nf = f as i32 + df;
                        if (0..8).contains(&nf) && wp_file[nf as usize] > 0 && wp_max_r[nf as usize] < r {
                            blocked = true;
                            break;
                        }
                    }
                    if !blocked { score -= [0, 80, 48, 28, 14, 0, 0, 0][r as usize]; }
                }
            }
        }

        if self.turn == Color::White { score } else { -score }
    }
}

pub fn describe_move(b: &Position, m: Move) -> String {
    let p_prefix = match b.sq[m.from as usize].map(|p| p.kind) {
        Some(PieceKind::Knight) => "N",
        Some(PieceKind::Bishop) => "B",
        Some(PieceKind::Rook) => "R",
        Some(PieceKind::Queen) => "Q",
        Some(PieceKind::King) => "K",
        _ => "",
    };
    let cap = if b.sq[m.to as usize].is_some() { "x" } else { "\u{2192}" };
    format!("{p_prefix}{}{cap}{}", sq_name(m.from), sq_name(m.to))
}

#[derive(Clone)]
pub struct Line {
    pub rank: i32,
    pub mv: Move,
    pub cp: Option<i32>,
    pub mate: Option<i32>,
    pub win: f64,
    pub pv: Vec<Move>,
}

#[derive(Clone, Copy, Default)]
struct TTEntry {
    key: u64,
    depth: i8,
    flag: u8, // 1=exact, 2=lower, 3=upper
    score: i32,
    best_from: u8,
    best_to: u8,
}

const TT_SIZE: usize = 1 << 16;

struct SearchCtx {
    start: Instant,
    limit_ms: u64,
    nodes: u64,
    aborted: bool,
    killers: [[Option<Move>; 2]; 32],
    history: [[[i32; 64]; 64]; 2],
    tt: Vec<TTEntry>,
}

impl SearchCtx {
    fn check_time(&mut self) -> bool {
        self.nodes += 1;
        if (self.nodes & 1023) == 0 && self.start.elapsed().as_millis() as u64 >= self.limit_ms {
            self.aborted = true;
        }
        self.aborted
    }
}

fn score_move(b: &Position, m: Move, killers: [Option<Move>; 2], tt_mv: Option<(u8, u8)>, hist: &[[i32; 64]; 64]) -> i32 {
    if tt_mv == Some((m.from, m.to)) { return 1_000_000; }
    let mut s = 0;
    if let Some(vic) = b.sq[m.to as usize] {
        let att = b.sq[m.from as usize].map(|p| VAL[p.kind as usize]).unwrap_or(100);
        s += 100_000 + VAL[vic.kind as usize] * 10 - att;
    }
    if m.promo != 0 { s += 90_000 + m.promo as i32 * 100; }
    if killers[0] == Some(m) { s += 50_000; }
    else if killers[1] == Some(m) { s += 40_000; }
    else { s += hist[m.from as usize][m.to as usize].min(30_000); }
    s
}

fn qsearch(b: &Position, mut alpha: i32, beta: i32, ctx: &mut SearchCtx, ply: usize) -> i32 {
    if ctx.check_time() { return 0; }
    let stand = b.eval();
    if stand >= beta { return beta; }
    if stand > alpha { alpha = stand; }
    if ply >= 6 { return alpha; }
    let mut caps = b.pseudo_moves(true);
    let side = b.turn as usize;
    caps.sort_by_key(|&m| -score_move(b, m, [None, None], None, &ctx.history[side]));
    let us = b.turn;
    for m in caps {
        let next = b.make_move(m);
        if next.in_check(us) { continue; }
        let sc = -qsearch(&next, -beta, -alpha, ctx, ply + 1);
        if ctx.aborted { return 0; }
        if sc >= beta { return beta; }
        if sc > alpha { alpha = sc; }
    }
    alpha
}

fn alphabeta(b: &Position, depth: i32, mut alpha: i32, beta: i32, ply: usize, ctx: &mut SearchCtx, pv_out: &mut Vec<Move>) -> i32 {
    if ctx.check_time() { return 0; }
    if depth <= 0 {
        return qsearch(b, alpha, beta, ctx, 0);
    }
    let key = b.hash();
    let tti = (key as usize) & (TT_SIZE - 1);
    let orig_alpha = alpha;
    let mut tt_mv = None;
    if ply > 0 {
        let e = ctx.tt[tti];
        if e.key == key {
            tt_mv = Some((e.best_from, e.best_to));
            if e.depth as i32 >= depth {
                if e.flag == 1 { return e.score; }
                if e.flag == 2 && e.score >= beta { return e.score; }
                if e.flag == 3 && e.score <= alpha { return e.score; }
            }
        }
    }
    let in_chk = b.in_check(b.turn);
    let d = if in_chk && ply < 16 { depth + 1 } else { depth };

    // Null Move Pruning (significant tactical depth boost)
    if !in_chk && d >= 3 && ply > 0 && beta < 28_000 && b.has_non_pawn(b.turn) {
        let mut null_b = b.clone();
        null_b.turn = b.turn.flip();
        null_b.ep = None;
        let mut dummy = Vec::new();
        let sc = -alphabeta(&null_b, d - 3, -beta, -beta + 1, ply + 1, ctx, &mut dummy);
        if ctx.aborted { return 0; }
        if sc >= beta { return beta; }
    }

    let mut moves = b.legal_moves();
    if moves.is_empty() {
        return if in_chk { -30_000 + ply as i32 } else { 0 };
    }
    let k = ctx.killers[ply.min(31)];
    let side = b.turn as usize;
    moves.sort_by_key(|&m| -score_move(b, m, k, tt_mv, &ctx.history[side]));

    let mut best_pv = Vec::new();
    let mut best_mv = moves[0];
    for (idx, m) in moves.into_iter().enumerate() {
        let next = b.make_move(m);
        let mut child_pv = Vec::new();
        let sc = if idx == 0 {
            -alphabeta(&next, d - 1, -beta, -alpha, ply + 1, ctx, &mut child_pv)
        } else {
            let lmr = if idx >= 4 && d >= 3 && b.sq[m.to as usize].is_none() && m.promo == 0 && !in_chk { 1 } else { 0 };
            let mut s = -alphabeta(&next, d - 1 - lmr, -alpha - 1, -alpha, ply + 1, ctx, &mut child_pv);
            if !ctx.aborted && s > alpha && (lmr > 0 || s < beta) {
                child_pv.clear();
                s = -alphabeta(&next, d - 1, -beta, -alpha, ply + 1, ctx, &mut child_pv);
            }
            s
        };
        if ctx.aborted { return 0; }
        if sc >= beta {
            if b.sq[m.to as usize].is_none() && ply < 32 {
                ctx.killers[ply][1] = ctx.killers[ply][0];
                ctx.killers[ply][0] = Some(m);
                ctx.history[side][m.from as usize][m.to as usize] += depth * depth;
            }
            ctx.tt[tti] = TTEntry { key, depth: depth.clamp(0, 120) as i8, flag: 2, score: beta, best_from: m.from, best_to: m.to };
            return beta;
        }
        if sc > alpha {
            alpha = sc;
            best_mv = m;
            best_pv.clear();
            best_pv.push(m);
            best_pv.extend(child_pv);
        }
    }
    let flag = if alpha <= orig_alpha { 3 } else { 1 };
    ctx.tt[tti] = TTEntry { key, depth: depth.clamp(0, 120) as i8, flag, score: alpha, best_from: best_mv.from, best_to: best_mv.to };
    *pv_out = best_pv;
    alpha
}

pub fn search_multipv(b: &Position, max_depth: i32, limit_ms: u64, num_lines: usize) -> Vec<Line> {
    let moves = b.legal_moves();
    if moves.is_empty() { return Vec::new(); }
    let mut ctx = SearchCtx {
        start: Instant::now(),
        limit_ms,
        nodes: 0,
        aborted: false,
        killers: [[None; 2]; 32],
        history: [[[0i32; 64]; 64]; 2],
        tt: vec![TTEntry::default(); TT_SIZE],
    };
    let mut best_results: Vec<(Move, i32, Vec<Move>)> = Vec::new();
    for depth in 1..=max_depth.max(1) {
        let mut iter_res: Vec<(Move, i32, Vec<Move>)> = Vec::new();
        let mut ordered = moves.clone();
        if !best_results.is_empty() {
            let order: Vec<Move> = best_results.iter().map(|x| x.0).collect();
            ordered.sort_by_key(|m| order.iter().position(|x| x == m).unwrap_or(999));
        }
        for &m in &ordered {
            let next = b.make_move(m);
            let mut child_pv = Vec::new();
            let sc = -alphabeta(&next, depth - 1, -40_000, 40_000, 1, &mut ctx, &mut child_pv);
            if ctx.aborted { break; }
            let mut pv = vec![m];
            pv.extend(child_pv);
            iter_res.push((m, sc, pv));
        }
        if ctx.aborted { break; }
        // Strict descending sort with deterministic tie-breaker so #1 is always best & stable
        iter_res.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.from.cmp(&b.0.from))
                .then_with(|| a.0.to.cmp(&b.0.to))
                .then_with(|| a.0.promo.cmp(&b.0.promo))
        });
        best_results = iter_res;
        if ctx.start.elapsed().as_millis() as u64 >= (limit_ms * 3) / 4 {
            break;
        }
    }
    if best_results.is_empty() {
        let m = moves[0];
        let sc = -b.make_move(m).eval();
        best_results.push((m, sc, vec![m]));
    }
    best_results.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0.from.cmp(&b.0.from))
            .then_with(|| a.0.to.cmp(&b.0.to))
            .then_with(|| a.0.promo.cmp(&b.0.promo))
    });
    best_results
        .into_iter()
        .take(num_lines)
        .enumerate()
        .map(|(i, (mv, sc, pv))| {
            let (cp, mate) = if sc.abs() > 29_000 {
                let plies = 30_000 - sc.abs();
                let moves_to = (plies + 1) / 2;
                (None, Some(if sc > 0 { moves_to } else { -moves_to }))
            } else {
                (Some(sc), None)
            };
            let win = match mate {
                Some(m) => if m > 0 { 100.0 } else { 0.0 },
                None => win_from_cp(sc),
            };
            Line { rank: (i + 1) as i32, mv, cp, mate, win, pv }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipv_strictly_sorted_best_first() {
        let pos = Position::from_fen("rnbqkbnr/ppp2ppp/8/3pp3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 3").unwrap();
        let lines = search_multipv(&pos, 5, 600, 3);
        assert!(lines.len() >= 2);
        for w in lines.windows(2) {
            assert!(w[0].win >= w[1].win, "lines not sorted: {} < {}", w[0].win, w[1].win);
        }
    }

    #[test]
    fn finds_mate_in_one() {
        // White Q on h5, B on c4 -> Qxf7#
        let pos = Position::from_fen("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4").unwrap();
        let lines = search_multipv(&pos, 4, 400, 3);
        assert_eq!(lines[0].mv.uci(), "h5f7");
        assert_eq!(lines[0].mate, Some(1));
    }
}
