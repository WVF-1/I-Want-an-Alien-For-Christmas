use crate::model::Kind;
use plotters::coord::Shift;
use plotters::prelude::*;
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{error::Error, f64::consts::TAU};

pub type Canvas<'a> = DrawingArea<BitMapBackend<'a>, Shift>;
pub type DrawResult = Result<(), Box<dyn Error>>;
pub type XY = (i32, i32);
pub const BG: RGBColor = RGBColor(8, 16, 32);
pub const PANEL: RGBColor = RGBColor(15, 30, 48);
pub const GRID: RGBColor = RGBColor(40, 65, 83);
pub const DIM: RGBColor = RGBColor(109, 139, 161);
pub const ICE: RGBColor = RGBColor(221, 242, 246);
pub const PINE: RGBColor = RGBColor(29, 108, 83);
pub const MINT: RGBColor = RGBColor(77, 233, 175);
pub const RED: RGBColor = RGBColor(244, 73, 91);
pub const PINK: RGBColor = RGBColor(255, 153, 192);
pub const GOLD: RGBColor = RGBColor(255, 200, 91);
pub const BLUE: RGBColor = RGBColor(113, 194, 255);
pub const VIOLET: RGBColor = RGBColor(191, 132, 255);

pub fn color(k: Kind) -> RGBColor {
    match k {
        Kind::Santa => RED,
        Kind::TicTac => ICE,
        Kind::Saucer => MINT,
        Kind::Mothership => VIOLET,
        Kind::Triangle => BLUE,
        Kind::Rocket => GOLD,
        Kind::Scout => PINK,
        Kind::Bird => RGBColor(134, 170, 204),
    }
}
pub fn rect(c: &Canvas, a: XY, b: XY, col: RGBColor) -> DrawResult {
    c.draw(&Rectangle::new([a, b], col.filled()))?;
    Ok(())
}
pub fn line(c: &Canvas, pts: Vec<XY>, col: RGBColor, width: u32) -> DrawResult {
    if pts.len() > 1 {
        c.draw(&PathElement::new(pts, col.stroke_width(width)))?;
    }
    Ok(())
}
pub fn poly(c: &Canvas, pts: Vec<XY>, col: RGBColor) -> DrawResult {
    c.draw(&Polygon::new(pts, col.filled()))?;
    Ok(())
}
pub fn dot(c: &Canvas, p: XY, r: i32, col: RGBColor) -> DrawResult {
    c.draw(&Circle::new(p, r.max(1), col.filled()))?;
    Ok(())
}
pub fn ring(c: &Canvas, p: XY, r: i32, col: RGBColor, width: u32) -> DrawResult {
    if r > 0 {
        c.draw(&Circle::new(p, r, col.stroke_width(width)))?;
    }
    Ok(())
}
pub fn label(c: &Canvas, s: &str, p: XY, size: u32, col: RGBColor) -> DrawResult {
    c.draw(&Text::new(
        s.to_owned(),
        p,
        ("sans-serif", size).into_font().color(&col),
    ))?;
    Ok(())
}
pub fn ellipse(c: &Canvas, p: XY, rx: f64, ry: f64, col: RGBColor) -> DrawResult {
    let pts = (0..48)
        .map(|i| {
            let a = TAU * i as f64 / 48.0;
            (p.0 + (rx * a.cos()) as i32, p.1 + (ry * a.sin()) as i32)
        })
        .collect();
    poly(c, pts, col)
}
pub fn panel(c: &Canvas, a: XY, b: XY) -> DrawResult {
    rect(c, a, b, GRID)?;
    rect(c, (a.0 + 1, a.1 + 1), (b.0 - 1, b.1 - 1), PANEL)
}
pub fn stars(c: &Canvas, a: XY, b: XY, count: usize, seed: u64) -> DrawResult {
    let mut rng = StdRng::seed_from_u64(seed);
    for _ in 0..count {
        let p = (rng.gen_range(a.0..b.0), rng.gen_range(a.1..b.1));
        let col = [DIM, BLUE, ICE, GOLD][rng.gen_range(0..4)];
        let r = if rng.gen_bool(0.07) { 2 } else { 1 };
        dot(c, p, r, col)?;
        if r == 2 {
            line(c, vec![(p.0 - 4, p.1), (p.0 + 4, p.1)], col, 1)?;
            line(c, vec![(p.0, p.1 - 4), (p.0, p.1 + 4)], col, 1)?;
        }
    }
    Ok(())
}
pub fn aurora(c: &Canvas, a: XY, b: XY) -> DrawResult {
    let w = b.0 - a.0;
    let h = b.1 - a.1;
    for (band, col) in [
        (0, RGBColor(18, 49, 61)),
        (1, RGBColor(21, 62, 67)),
        (2, RGBColor(25, 72, 69)),
        (3, RGBColor(24, 53, 69)),
    ] {
        let top = (0..=80)
            .map(|i| {
                let t = i as f64 / 80.0;
                let y = a.1 as f64
                    + h as f64
                        * (0.11
                            + 0.043 * (t * 8.0 + 0.7).sin()
                            + 0.018 * (t * 19.0).sin()
                            + band as f64 * 0.018);
                (a.0 + (w as f64 * t) as i32, y as i32)
            })
            .collect::<Vec<_>>();
        let mut shape = top.clone();
        shape.extend(
            top.iter()
                .rev()
                .map(|&(x, y)| (x, y + (h as f64 * 0.022) as i32)),
        );
        poly(c, shape, col)?;
    }
    Ok(())
}
pub fn mountains(c: &Canvas, y: i32) -> DrawResult {
    poly(
        c,
        vec![
            (0, y),
            (0, y - 30),
            (120, y - 85),
            (210, y - 35),
            (320, y - 105),
            (430, y - 45),
            (530, y - 78),
            (660, y - 20),
            (780, y - 92),
            (920, y - 30),
            (1050, y - 100),
            (1200, y - 38),
            (1200, y + 12),
        ],
        RGBColor(24, 49, 69),
    )?;
    poly(
        c,
        vec![
            (0, y + 10),
            (0, y - 10),
            (150, y - 30),
            (290, y - 8),
            (470, y - 42),
            (610, y - 8),
            (770, y - 33),
            (940, y - 5),
            (1080, y - 38),
            (1200, y - 15),
            (1200, y + 12),
        ],
        PINE,
    )?;
    for (x, dy, h) in [
        (45, -11, 28),
        (68, -15, 37),
        (95, -20, 27),
        (175, -23, 35),
        (345, -15, 28),
        (374, -20, 38),
        (805, -23, 32),
        (832, -18, 24),
        (1020, -23, 32),
        (1050, -28, 39),
        (1140, -19, 29),
    ] {
        let base = y + dy;
        for j in 0..3 {
            let yy = base - h + j * h / 4;
            let half = (j + 2) * h / 9;
            poly(
                c,
                vec![(x, yy), (x - half, yy + h / 2), (x + half, yy + h / 2)],
                RGBColor(13, 65, 52),
            )?;
        }
        for j in 0..3 {
            let col = [GOLD, RED, MINT][j as usize];
            dot(c, (x + (j - 1) * h / 8, base - h / 2 + j * h / 8), 2, col)?;
        }
    }
    Ok(())
}

/// Vector sprites are original illustrations. Their size is an artistic choice.
pub fn sprite(c: &Canvas, k: Kind, p: XY, s: f64) -> DrawResult {
    let xy = |x: f64, y: f64| (p.0 + (x * s) as i32, p.1 + (y * s) as i32);
    let el =
        |x: f64, y: f64, rx: f64, ry: f64, col: RGBColor| ellipse(c, xy(x, y), rx * s, ry * s, col);
    let pg =
        |v: &[(f64, f64)], col: RGBColor| poly(c, v.iter().map(|&(x, y)| xy(x, y)).collect(), col);
    let ln = |v: &[(f64, f64)], col: RGBColor, w: u32| {
        line(c, v.iter().map(|&(x, y)| xy(x, y)).collect(), col, w)
    };
    // Concentric low intensity light around each illustrated craft.
    let tint = color(k);
    for level in (1..=3).rev() {
        let mix = |v: u8, base: u8| {
            ((v as u16 * level as u16 + base as u16 * (24 - level as u16)) / 24) as u8
        };
        let glow = RGBColor(mix(tint.0, 15), mix(tint.1, 30), mix(tint.2, 48));
        ellipse(
            c,
            p,
            s * (1.0 + level as f64 * 0.12),
            s * (0.36 + level as f64 * 0.10),
            glow,
        )?;
    }
    match k {
        Kind::Santa => {
            ln(
                &[(-1.05, 0.3), (-0.8, 0.55), (0.65, 0.55), (0.98, 0.25)],
                GOLD,
                3,
            )?;
            pg(
                &[(-0.75, -0.15), (0.55, -0.15), (0.35, 0.32), (-0.56, 0.32)],
                RED,
            )?;
            el(-0.2, -0.43, 0.26, 0.26, ICE)?;
            pg(&[(-0.5, -0.5), (-0.25, -0.92), (0.02, -0.57)], RED)?;
            el(-0.27, -0.33, 0.18, 0.15, ICE)?;
            pg(&[(-0.68, -0.15), (-0.44, -0.34), (-0.2, -0.1)], ICE)?;
            for (x, col) in [(0.02, GOLD), (0.27, MINT)] {
                pg(
                    &[(x, -0.17), (x + 0.2, -0.17), (x + 0.2, -0.39), (x, -0.39)],
                    col,
                )?;
                ln(&[(x + 0.1, -0.4), (x + 0.1, -0.17)], RED, 1)?;
            }
            el(-0.47, -0.62, 0.09, 0.09, ICE)?;
        }
        Kind::TicTac => {
            el(0.0, 0.12, 1.0, 0.34, BLUE)?;
            el(0.0, 0.0, 0.94, 0.30, ICE)?;
            ln(&[(-0.55, 0.12), (0.52, 0.12)], DIM, 1)?;
        }
        Kind::Saucer => {
            el(0.0, 0.12, 1.05, 0.28, MINT)?;
            el(0.0, -0.08, 0.53, 0.36, BLUE)?;
            el(-0.12, -0.23, 0.26, 0.09, ICE)?;
            for x in [-0.7, -0.35, 0.0, 0.35, 0.7] {
                el(x, 0.18, 0.07, 0.07, GOLD)?;
            }
            ln(
                &[(-0.92, 0.06), (-0.4, 0.14), (0.4, 0.14), (0.92, 0.06)],
                ICE,
                1,
            )?;
        }
        Kind::Mothership => {
            el(0.0, 0.12, 1.1, 0.30, VIOLET)?;
            pg(
                &[(-0.8, -0.02), (-0.42, -0.55), (0.42, -0.55), (0.8, -0.02)],
                BLUE,
            )?;
            el(0.0, -0.40, 0.3, 0.12, ICE)?;
            for x in [-0.8, -0.53, -0.26, 0.0, 0.26, 0.53, 0.8] {
                el(x, 0.19, 0.065, 0.08, PINK)?;
            }
            ln(
                &[(-1.0, 0.01), (-0.52, 0.08), (0.52, 0.08), (1.0, 0.01)],
                ICE,
                2,
            )?;
            pg(
                &[(-0.29, 0.31), (0.29, 0.31), (0.17, 0.48), (-0.17, 0.48)],
                GRID,
            )?;
            for x in [-0.48, 0.48] {
                ln(&[(x, -0.43), (x * 1.3, -0.06)], MINT, 1)?;
            }
        }
        Kind::Triangle => {
            pg(&[(-1.0, 0.47), (0.0, -0.78), (1.0, 0.47)], BLUE)?;
            pg(&[(-0.66, 0.28), (0.0, -0.51), (0.66, 0.28)], GRID)?;
            for (x, y) in [(-0.8, 0.34), (0.0, -0.55), (0.8, 0.34)] {
                el(x, y, 0.09, 0.09, MINT)?;
            }
        }
        Kind::Rocket => {
            pg(&[(-0.23, 0.4), (0.0, 1.02), (0.23, 0.4)], RED)?;
            pg(&[(-0.15, 0.43), (0.0, 0.83), (0.15, 0.43)], GOLD)?;
            pg(&[(-0.23, 0.31), (-0.46, 0.51), (-0.24, -0.1)], RED)?;
            pg(&[(0.23, 0.31), (0.46, 0.51), (0.24, -0.1)], RED)?;
            pg(
                &[
                    (-0.24, 0.35),
                    (-0.26, -0.38),
                    (0.0, -0.87),
                    (0.26, -0.38),
                    (0.24, 0.35),
                ],
                ICE,
            )?;
            el(0.0, -0.23, 0.16, 0.16, BLUE)?;
        }
        Kind::Scout => {
            el(0.0, 0.0, 0.48, 0.33, PINK)?;
            el(0.0, -0.08, 0.27, 0.18, VIOLET)?;
            el(-0.1, -0.15, 0.1, 0.06, ICE)?;
        }
        Kind::Bird => {
            pg(
                &[
                    (-1.0, -0.4),
                    (-0.43, -0.28),
                    (0.0, 0.1),
                    (0.43, -0.28),
                    (1.0, -0.4),
                    (0.4, 0.22),
                    (0.0, 0.35),
                    (-0.4, 0.22),
                ],
                ICE,
            )?;
            el(0.13, 0.06, 0.20, 0.13, BLUE)?;
        }
    }
    Ok(())
}

pub fn header(c: &Canvas, n: usize, title: &str, subtitle: &str) -> DrawResult {
    c.fill(&BG)?;
    rect(c, (0, 0), (1200, 7), MINT)?;
    // The small masthead and the title occupy separate bands.
    rect(c, (0, 7), (1200, 88), BG)?;
    label(
        c,
        "BUILDING DATA TOGETHER   /   CHRISTMAS SKY",
        (32, 16),
        14,
        MINT,
    )?;
    label(c, title, (30, 37), 32, ICE)?;
    label(c, subtitle, (32, 75), 15, DIM)?;
    line(c, vec![(30, 104), (1170, 104)], GRID, 1)?;
    line(c, vec![(30, 757), (1170, 757)], GRID, 1)?;
    label(
        c,
        "NORTH POLE  /  FICTIONAL FLIGHT STUDIO",
        (32, 769),
        13,
        DIM,
    )?;
    label(c, &format!("FIGURE {:02} / 17", n), (1030, 769), 13, MINT)?;
    Ok(())
}
pub fn legend(c: &Canvas, x: i32, y: i32, kinds: &[Kind]) -> DrawResult {
    for (i, &k) in kinds.iter().enumerate() {
        let xx = x + (i as i32 % 4) * 260;
        let yy = y + (i as i32 / 4) * 27;
        dot(c, (xx, yy + 8), 5, color(k))?;
        label(c, k.name(), (xx + 13, yy), 15, ICE)?;
    }
    Ok(())
}
