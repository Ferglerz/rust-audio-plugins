//! Compile on edit or preset load. The audio thread only sees checked,
//! loop-free postfix instructions with a statically bounded stack.
use crate::morph::Sources;
use crate::patch::{
    AUX_MOD, CHORD_SIZE, CHORD_SPAN, GAIN_REDUCTION, GLIDE_VELOCITY,
    MAIN_MOD, MOD_WHEEL, ORBIT_ACCEL, ORBIT_CURVATURE, ORBIT_DIR_X, ORBIT_DIR_Y,
    ORBIT_PROXIMITY, ORBIT_SPEED, PITCH_WHEEL, PRESSURE, SLIDE,
};
use serde::{Deserialize, Serialize};

const LIMIT: usize = 128;

#[derive(Clone, Copy, Default, Debug)]
pub struct Context {
    pub key: f32,
    pub dz: f32,
    pub gate: f32,
    pub env: f32,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Op {
    #[default]
    Phase,
    Draw,
    Key,
    Dz,
    Gate,
    Env,
    Source(u8),
    Number(f32),
    Neg,
    Sin,
    Cos,
    Abs,
    Wrap,
    Floor,
    Tri,
    Ease,
    Add,
    Sub,
    Mul,
    Div,
    Greater,
    Min,
    Max,
    Pow,
    Mix,
    Clamp,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Formula {
    text: [u8; LIMIT],
    code: [Op; LIMIT],
    len: usize,
    hash: u64,
    source_mask: u64,
    uses_phase: bool,
    uses_draw: bool,
    uses_ctx: bool,
    constant: f32,
}

impl Default for Formula {
    fn default() -> Self {
        Self {
            text: [0; LIMIT],
            code: [Op::Phase; LIMIT],
            len: 0,
            hash: 0xcbf29ce484222325,
            source_mask: (1 << 9) | (1 << 10),
            uses_phase: true,
            uses_draw: true,
            uses_ctx: false,
            constant: 0.,
        }
    }
}

impl Serialize for Formula {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.text())
    }
}

impl<'de> Deserialize<'de> for Formula {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::compile(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

impl Formula {
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.text)
            .unwrap()
            .trim_end_matches('\0')
    }
    #[inline]
    pub fn hash(&self) -> u64 {
        self.hash
    }
    #[inline]
    pub fn op_len(&self) -> usize {
        self.len
    }
    #[inline]
    pub fn source_mask(&self) -> u64 {
        self.source_mask
    }
    #[inline]
    pub fn uses_phase(&self) -> bool {
        self.uses_phase
    }
    #[inline]
    pub fn uses_ctx(&self) -> bool {
        self.uses_ctx
    }
    #[inline]
    pub fn is_constant(&self) -> bool {
        !self.uses_phase && !self.uses_draw && !self.uses_ctx && self.source_mask == 0
    }
    #[inline]
    pub fn is_phase_only(&self) -> bool {
        !self.uses_ctx && self.source_mask == 0
    }
    #[inline]
    pub fn constant(&self) -> f32 {
        self.constant
    }
    pub fn compile(text: &str) -> Result<Self, &'static str> {
        let text = text.trim();
        if text.len() > LIMIT || !text.is_ascii() {
            return Err("Use up to 128 ASCII characters");
        }
        let mut out = Self::default();
        if text.is_empty() {
            return Ok(out);
        }
        out.text[..text.len()].copy_from_slice(text.as_bytes());
        let mut h = 0xcbf29ce484222325u64;
        for &b in text.as_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        out.hash = h;
        let mut parser = Parser {
            rest: text,
            out: &mut out,
        };
        parser.expr(0)?;
        if !parser.rest.trim().is_empty() {
            return Err("Expected an operator");
        }
        out.source_mask = 0;
        out.uses_phase = false;
        out.uses_draw = false;
        out.uses_ctx = false;
        for &op in &out.code[..out.len] {
            match op {
                Op::Phase => out.uses_phase = true,
                Op::Draw => out.uses_draw = true,
                Op::Key | Op::Dz | Op::Gate | Op::Env => out.uses_ctx = true,
                Op::Source(i) => out.source_mask |= 1u64 << i,
                _ => {}
            }
        }
        if out.is_constant() {
            out.constant = out.evaluate_ops(0., 0., &[0.; crate::patch::SOURCES.len()], Context::default());
        }
        Ok(out)
    }
    pub fn evaluate(&self, t: f32, draw: f32, src: &Sources) -> f32 {
        self.evaluate_with(t, draw, src, Context::default())
    }
    #[inline]
    pub fn evaluate_with(&self, t: f32, draw: f32, src: &Sources, ctx: Context) -> f32 {
        if self.len == 0 {
            return 0.5 + 0.5 * crate::studio::sin_turns(t + src[9] * draw + 0.5 * src[10]);
        }
        if self.is_constant() {
            return self.constant;
        }
        self.evaluate_ops(t, draw, src, ctx)
    }
    fn evaluate_ops(&self, t: f32, draw: f32, src: &Sources, ctx: Context) -> f32 {
        use Op::*;
        let mut stack = [0.; LIMIT];
        let mut n = 0;
        for op in &self.code[..self.len] {
            let v = match *op {
                Phase => t,
                Draw => draw,
                Key => ctx.key,
                Dz => ctx.dz,
                Gate => ctx.gate,
                Env => ctx.env,
                Source(i) => src[i as usize],
                Number(v) => v,
                Neg | Sin | Cos | Abs | Wrap | Floor | Tri | Ease => {
                    n -= 1;
                    let a: f32 = stack[n];
                    match op {
                        Neg => -a,
                        Sin => crate::studio::sin_turns(a),
                        Cos => crate::studio::sin_turns(a + 0.25),
                        Abs => a.abs(),
                        Wrap => a - a.floor(),
                        Floor => a.floor(),
                        Ease => {
                            let c = a.clamp(0., 1.);
                            c * c * (3. - 2. * c)
                        }
                        _ => 1. - 2. * (a - a.floor() - 0.5).abs(),
                    }
                }
                Mix | Clamp => {
                    n -= 3;
                    let a = stack[n];
                    let b = stack[n + 1];
                    let c = stack[n + 2];
                    match op {
                        Mix => a + (b - a) * c.clamp(0., 1.),
                        _ => a.clamp(b.min(c), b.max(c)),
                    }
                }
                _ => {
                    n -= 2;
                    let a = stack[n];
                    let b = stack[n + 1];
                    match op {
                        Add => a + b,
                        Sub => a - b,
                        Mul => a * b,
                        Div => {
                            if b == 0. {
                                0.
                            } else {
                                a / b
                            }
                        }
                        Greater => (a > b) as u8 as f32,
                        Min => a.min(b),
                        Pow => a.max(0.).powf(b.clamp(-8., 8.)),
                        _ => a.max(b),
                    }
                }
            };
            stack[n] = if v.is_finite() {
                v.clamp(-1e6, 1e6)
            } else {
                0.
            };
            n += 1;
        }
        stack[0].clamp(0., 1.)
    }
}

struct Parser<'a> {
    rest: &'a str,
    out: &'a mut Formula,
}

impl Parser<'_> {
    fn emit(&mut self, op: Op) {
        // Every instruction consumes at least one input character.
        self.out.code[self.out.len] = op;
        self.out.len += 1;
    }
    fn take(&mut self, c: char) -> bool {
        self.rest = self.rest.trim_start();
        if let Some(tail) = self.rest.strip_prefix(c) {
            self.rest = tail;
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8) -> Result<(), &'static str> {
        use Op::*;
        if self.take('-') {
            self.expr(4)?;
            self.emit(Neg)
        } else if self.take('(') {
            self.expr(0)?;
            if !self.take(')') {
                return Err("Missing )");
            }
        } else {
            let number = self
                .rest
                .starts_with(|c: char| c.is_ascii_digit() || c == '.');
            let size = self
                .rest
                .bytes()
                .take_while(|b| {
                    if number {
                        b.is_ascii_digit() || *b == b'.'
                    } else {
                        b.is_ascii_alphanumeric()
                    }
                })
                .count();
            let (word, rest) = self.rest.split_at(size);
            self.rest = rest;
            let op = match word {
                "t" => Phase,
                "d" => Draw,
                "x" => Source(9),
                "y" => Source(10),
                "m3" => Source(11),
                "m4" => Source(12),
                "v" => Source(3),
                "glide" => Source(GLIDE_VELOCITY as u8),
                "size" => Source(CHORD_SIZE as u8),
                "span" => Source(CHORD_SPAN as u8),
                "gr" => Source(GAIN_REDUCTION as u8),
                "ospd" => Source(ORBIT_SPEED as u8),
                "oacc" => Source(ORBIT_ACCEL as u8),
                "odx" => Source(ORBIT_DIR_X as u8),
                "ody" => Source(ORBIT_DIR_Y as u8),
                "ocrv" => Source(ORBIT_CURVATURE as u8),
                "oprx" => Source(ORBIT_PROXIMITY as u8),
                "p" | "z" => Source(PRESSURE as u8),
                "s" => Source(SLIDE as u8),
                "w" => Source(MOD_WHEEL as u8),
                "bend" => Source(PITCH_WHEEL as u8),
                "key" | "k" => Key,
                "dz" => Dz,
                "gate" | "g" => Gate,
                "env" | "a" => Env,
                "in" => Source(MAIN_MOD as u8),
                "ax" => Source(AUX_MOD as u8),
                "l1" => Source(0),
                "l2" => Source(1),
                "l3" => Source(15),
                "l4" => Source(16),
                "e1" => Source(2),
                "e2" => Source(5),
                "e3" => Source(6),
                "e4" => Source(crate::patch::ENV4_SOURCE as u8),
                "e5" => Source(17),
                "e6" => Source(18),
                "e7" => Source(19),
                "e8" => Source(20),
                "r" => Source(7),
                "smooth" => Source(8),
                "sin" | "cos" | "abs" | "wrap" | "floor" | "tri" | "ease" | "min" | "max"
                | "pow" | "mix" | "clamp" => {
                    if !self.take('(') {
                        return Err("Expected ( after function");
                    }
                    self.expr(0)?;
                    let arity = match word {
                        "min" | "max" | "pow" => 2,
                        "mix" | "clamp" => 3,
                        _ => 1,
                    };
                    if arity >= 2 {
                        if !self.take(',') {
                            return Err("Expected comma and argument");
                        }
                        self.expr(0)?;
                    }
                    if arity == 3 {
                        if !self.take(',') {
                            return Err("Expected third argument");
                        }
                        self.expr(0)?;
                    }
                    if !self.take(')') {
                        return Err("Missing )");
                    }
                    match word {
                        "sin" => Sin,
                        "cos" => Cos,
                        "abs" => Abs,
                        "wrap" => Wrap,
                        "floor" => Floor,
                        "tri" => Tri,
                        "ease" => Ease,
                        "min" => Min,
                        "pow" => Pow,
                        "mix" => Mix,
                        "clamp" => Clamp,
                        _ => Max,
                    }
                }
                _ if number => Number(word.parse().map_err(|_| "Invalid number")?),
                "" => return Err("Expected a value"),
                _ => return Err("Unknown source or function"),
            };
            self.emit(op);
        }
        loop {
            self.rest = self.rest.trim_start();
            let (prec, op) = match self.rest.as_bytes().first() {
                Some(b'>') => (1, Greater),
                Some(b'+') => (2, Add),
                Some(b'-') => (2, Sub),
                Some(b'*') => (3, Mul),
                Some(b'/') => (3, Div),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.rest = &self.rest[1..];
            self.expr(prec + 1)?;
            self.emit(op);
        }
        Ok(())
    }
}
