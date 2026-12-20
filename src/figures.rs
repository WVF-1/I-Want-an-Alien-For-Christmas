use crate::{
    art::*,
    model::{
        beacon_cycles, light_level, position, scout_position, speed, Kind, Point, Waypoint, CAST,
    },
};
use plotters::style::RGBColor;
use std::{f64::consts::TAU, fs::File, io::BufReader};

#[derive(Clone, Copy)]
struct Frame {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl Frame {
    fn at(self, p: Point) -> XY {
        (
            self.x + (self.w as f64 * p.x / 100.0) as i32,
            self.y + self.h - (self.h as f64 * p.y / 60.0) as i32,
        )
    }
    fn box_(self) -> (XY, XY) {
        ((self.x, self.y), (self.x + self.w, self.y + self.h))
    }
}
fn trail(c: &Canvas, f: Frame, k: Kind, end: f64) -> DrawResult {
    let points = (0..=100)
        .map(|i| f.at(position(k, end * i as f64 / 100.0)))
        .collect();
    line(c, points, color(k), 2)
}
fn stage(c: &Canvas, f: Frame, t: f64, kinds: &[Kind], paths: bool, seed: u64) -> DrawResult {
    let (a, b) = f.box_();
    panel(c, a, b)?;
    stars(
        c,
        (a.0 + 3, a.1 + 3),
        (b.0 - 3, b.1 - 3),
        (f.w * f.h / 2200) as usize,
        seed,
    )?;
    if paths {
        for &k in kinds {
            trail(c, f, k, t)?;
        }
    }
    for &k in kinds {
        let scale = match k {
            Kind::Mothership => f.w as f64 * 0.046,
            Kind::Scout => f.w as f64 * 0.018,
            Kind::Santa => f.w as f64 * 0.034,
            _ => f.w as f64 * 0.027,
        };
        sprite(c, k, f.at(position(k, t)), scale.max(7.0))?;
    }
    Ok(())
}
fn gridplot(c: &Canvas, a: XY, b: XY, nx: i32, ny: i32) -> DrawResult {
    panel(c, a, b)?;
    for i in 1..nx {
        let x = a.0 + (b.0 - a.0) * i / nx;
        line(c, vec![(x, a.1), (x, b.1)], GRID, 1)?;
    }
    for i in 1..ny {
        let y = a.1 + (b.1 - a.1) * i / ny;
        line(c, vec![(a.0, y), (b.0, y)], GRID, 1)?;
    }
    Ok(())
}
fn cloud(c: &Canvas, p: XY, s: f64, col: RGBColor) -> DrawResult {
    for (dx, dy, rx, ry) in [
        (-0.65, 0.0, 0.46, 0.22),
        (-0.25, -0.18, 0.42, 0.32),
        (0.22, -0.24, 0.46, 0.38),
        (0.65, -0.03, 0.39, 0.25),
        (0.0, 0.07, 0.75, 0.20),
    ] {
        ellipse(
            c,
            (p.0 + (dx * s) as i32, p.1 + (dy * s) as i32),
            rx * s,
            ry * s,
            col,
        )?;
    }
    Ok(())
}

pub fn draw(c: &Canvas, n: usize) -> DrawResult {
    match n {
        1 => premiere(c),
        2 => filmstrip(c),
        3 => lights(c),
        4 => formation(c),
        5 => scope(c),
        6 => speeds(c),
        7 => atlas(c),
        8 => docking(c),
        9 => cast(c),
        10 => clouds(c),
        11 => Err("Figure 11 requires route data".into()),
        12 => mirage(c),
        13 => motion(c),
        14 => profiles(c),
        15 => finale(c),
        _ => Err("Unknown figure".into()),
    }
}
pub fn title(n: usize) -> (&'static str, &'static str) {
    match n {
        1 => (
            "Christmas Sky Premiere",
            "An illustrated cast of visitors gathers above the North Pole",
        ),
        2 => (
            "Six Flight Moments",
            "Six snapshots from the same fictional flight sequence",
        ),
        3 => (
            "Craft Light Profiles",
            "Illustrated lighting choices for the Christmas cast",
        ),
        4 => (
            "Close Formation",
            "A magnified scene of two visitors crossing the same patch of sky",
        ),
        5 => (
            "North Pole Sky Scope",
            "A decorative circular view of the fictional stage at midflight",
        ),
        6 => (
            "Flight Speed Stories",
            "Speed along each authored path, in scene units per sequence",
        ),
        7 => (
            "Flight Path Atlas",
            "Complete authored paths across the fictional stage",
        ),
        8 => (
            "Mothership Arrival Cycle",
            "Three scouts leave their mothership and return",
        ),
        9 => (
            "Christmas Color Cast",
            "The recurring cast and its visual identities",
        ),
        10 => (
            "Clouds Across the Sky",
            "Three illustrated layers of winter cloud cover",
        ),
        11 => (
            "Santa Route Postcard",
            "The previous project’s waypoints on a world map",
        ),
        12 => (
            "Polar Mirage Gallery",
            "Three artistic interpretations of a shimmering polar sky",
        ),
        13 => (
            "Motion Through Time",
            "Position and speed from the authored paths",
        ),
        14 => (
            "Fictional Craft Profiles",
            "Design notes for the visitors in this story",
        ),
        15 => (
            "Christmas Sky Finale",
            "A closing portrait from the Building Data Together Rust season",
        ),
        _ => ("", ""),
    }
}
fn premiere(c: &Canvas) -> DrawResult {
    header(c, 1, title(1).0, title(1).1)?;
    panel(c, (32, 117), (1168, 665))?;
    aurora(c, (35, 120), (1165, 660))?;
    stars(c, (37, 122), (1163, 655), 380, 11)?;
    for (k, p, s) in [
        (Kind::Mothership, (610, 255), 96.0),
        (Kind::Scout, (785, 316), 30.0),
        (Kind::Santa, (310, 400), 74.0),
        (Kind::TicTac, (962, 246), 54.0),
        (Kind::Saucer, (965, 457), 60.0),
        (Kind::Triangle, (615, 485), 54.0),
        (Kind::Rocket, (155, 273), 45.0),
        (Kind::Bird, (350, 551), 34.0),
    ] {
        sprite(c, k, p, s)?;
    }
    mountains(c, 667)?;
    legend(c, 49, 699, &CAST)
}
fn filmstrip(c: &Canvas) -> DrawResult {
    header(c, 2, title(2).0, title(2).1)?;
    for i in 0..6 {
        let x = 32 + (i % 3) as i32 * 380;
        let y = 120 + (i / 3) as i32 * 310;
        label(
            c,
            &format!("Moment {:02}   /   t = {:.1}", i + 1, i as f64 / 5.0),
            (x + 9, y + 8),
            16,
            ICE,
        )?;
        stage(
            c,
            Frame {
                x: x + 5,
                y: y + 37,
                w: 364,
                h: 262,
            },
            i as f64 / 5.0,
            &CAST,
            false,
            20 + i as u64,
        )?;
    }
    Ok(())
}
fn lights(c: &Canvas) -> DrawResult {
    header(c, 3, title(3).0, title(3).1)?;
    for (i, &k) in CAST.iter().enumerate() {
        let x = 32 + (i % 4) as i32 * 285;
        let y = 120 + (i / 4) as i32 * 307;
        panel(c, (x, y), (x + 274, y + 292))?;
        let p = (x + 137, y + 120);
        for (r, col) in [
            (74, GRID),
            (58, RGBColor(43, 66, 85)),
            (42, RGBColor(62, 84, 105)),
        ] {
            ring(c, p, r, col, 2)?;
        }
        for j in 0..32 {
            let t = j as f64 / 32.0;
            let a = TAU * t - TAU / 4.0;
            let q = (p.0 + (74.0 * a.cos()) as i32, p.1 + (74.0 * a.sin()) as i32);
            let level = light_level(k, t);
            dot(
                c,
                q,
                2 + (level * 2.0) as i32,
                if level > 0.65 { color(k) } else { DIM },
            )?;
        }
        sprite(c, k, p, 48.0)?;
        label(c, k.name(), (x + 17, y + 218), 20, color(k))?;
        label(
            c,
            &format!("{:.0} beacon cycles / scene", beacon_cycles(k)),
            (x + 17, y + 250),
            14,
            DIM,
        )?;
    }
    Ok(())
}
fn formation(c: &Canvas) -> DrawResult {
    header(c, 4, title(4).0, title(4).1)?;
    for i in 0..2 {
        let y = 125 + i * 302;
        gridplot(c, (32, y), (1168, y + 276), 12, 4)?;
        label(
            c,
            if i == 0 {
                "01   Side by side"
            } else {
                "02   A crossing path"
            },
            (49, y + 15),
            19,
            ICE,
        )?;
        let a = (170, y + 160);
        let b = (1030, y + 110);
        line(c, vec![a, b], MINT, 3)?;
        let (q, r) = if i == 0 {
            ((480, y + 135), (630, y + 155))
        } else {
            ((560, y + 135), (620, y + 140))
        };
        line(c, vec![(170, y + 205), (1030, y + 75)], VIOLET, 3)?;
        sprite(c, Kind::Saucer, q, 42.0)?;
        sprite(c, Kind::Triangle, r, 38.0)?;
    }
    Ok(())
}
fn scope(c: &Canvas) -> DrawResult {
    header(c, 5, title(5).0, title(5).1)?;
    panel(c, (32, 120), (828, 742))?;
    let center = (427, 428);
    let radius = 273;
    for r in [55, 109, 164, 218, 273] {
        ring(c, center, r, PINE, 2)?;
    }
    for i in 0..24 {
        let a = TAU * i as f64 / 24.0;
        line(
            c,
            vec![
                (
                    center.0 + (25.0 * a.cos()) as i32,
                    center.1 + (25.0 * a.sin()) as i32,
                ),
                (
                    center.0 + (radius as f64 * a.cos()) as i32,
                    center.1 + (radius as f64 * a.sin()) as i32,
                ),
            ],
            GRID,
            1,
        )?;
    }
    let a = 5.55f64;
    poly(
        c,
        vec![
            center,
            (center.0 + radius, center.1),
            (
                center.0 + (radius as f64 * a.cos()) as i32,
                center.1 + (radius as f64 * a.sin()) as i32,
            ),
        ],
        PINE,
    )?;
    for (i, &k) in CAST.iter().enumerate() {
        let a = TAU * i as f64 / 8.0 + 0.2;
        let r = 95.0 + ((i * 37) % 150) as f64;
        let p = (
            center.0 + (r * a.cos()) as i32,
            center.1 + (r * a.sin()) as i32,
        );
        dot(c, p, 7, color(k))?;
        sprite(c, k, (p.0, p.1 - 15), 13.0)?;
    }
    label(c, "Cast key", (857, 140), 23, ICE)?;
    for (i, &k) in CAST.iter().enumerate() {
        let y = 192 + i as i32 * 57;
        dot(c, (870, y + 8), 6, color(k))?;
        label(c, k.name(), (890, y), 18, ICE)?;
    }
    Ok(())
}
fn speeds(c: &Canvas) -> DrawResult {
    header(c, 6, title(6).0, title(6).1)?;
    let kinds = [
        Kind::Santa,
        Kind::TicTac,
        Kind::Saucer,
        Kind::Triangle,
        Kind::Rocket,
        Kind::Scout,
    ];
    let (a, b) = ((92, 145), (1125, 610));
    gridplot(c, a, b, 10, 6)?;
    let ymax = kinds
        .iter()
        .flat_map(|&k| (0..=200).map(move |i| speed(k, i as f64 / 200.0)))
        .fold(0.0, f64::max)
        .ceil();
    for i in 0..=6 {
        label(
            c,
            &format!("{:.0}", ymax * i as f64 / 6.0),
            (36, b.1 - (b.1 - a.1) * i / 6 - 8),
            14,
            DIM,
        )?;
    }
    for i in 0..=5 {
        label(
            c,
            &format!("{:.1}", i as f64 / 5.0),
            (a.0 + (b.0 - a.0) * i / 5 - 10, 621),
            14,
            DIM,
        )?;
    }
    for &k in &kinds {
        let pts = (0..=200)
            .map(|i| {
                let t = i as f64 / 200.0;
                (
                    a.0 + ((b.0 - a.0) as f64 * t) as i32,
                    b.1 - (((b.1 - a.1) as f64 * speed(k, t) / ymax) as i32),
                )
            })
            .collect();
        line(c, pts, color(k), 3)?;
    }
    label(c, "Speed", (33, 120), 15, ICE)?;
    label(c, "Sequence time", (540, 645), 15, ICE)?;
    legend(c, 50, 685, &kinds)
}
fn atlas(c: &Canvas) -> DrawResult {
    header(c, 7, title(7).0, title(7).1)?;
    let f = Frame {
        x: 32,
        y: 120,
        w: 1136,
        h: 555,
    };
    let (a, b) = f.box_();
    gridplot(c, a, b, 10, 6)?;
    for &k in &CAST {
        trail(c, f, k, 1.0)?;
        sprite(c, k, f.at(position(k, 1.0)), 21.0)?;
    }
    legend(c, 48, 690, &CAST)
}
fn docking(c: &Canvas) -> DrawResult {
    header(c, 8, title(8).0, title(8).1)?;
    let names = ["In the hangar", "Departure", "Exploration", "Return"];
    for i in 0..4 {
        let x = 32 + (i % 2) as i32 * 570;
        let y = 120 + (i / 2) as i32 * 310;
        label(c, names[i], (x + 10, y + 5), 19, ICE)?;
        let t = [0.0, 0.25, 0.5, 1.0][i];
        panel(c, (x + 4, y + 37), (x + 557, y + 294))?;
        stars(c, (x + 8, y + 41), (x + 553, y + 290), 85, 80 + i as u64)?;
        let center = (x + 305, y + 115);
        let relative = |instance: usize, u: f64| {
            let m = position(Kind::Mothership, u);
            let s = scout_position(instance, u);
            (
                center.0 + ((s.x - m.x) * 5.0) as i32,
                center.1 + 35 - ((s.y - m.y) * 4.0) as i32,
            )
        };
        if i == 1 || i == 2 {
            for instance in 0..3 {
                let path = (0..=100)
                    .map(|j| relative(instance, t * j as f64 / 100.0))
                    .collect();
                line(c, path, PINK, 2)?;
            }
        }
        sprite(c, Kind::Mothership, center, 65.0)?;
        for instance in 0..3 {
            sprite(c, Kind::Scout, relative(instance, t), 12.0)?;
        }
    }
    Ok(())
}
fn cast(c: &Canvas) -> DrawResult {
    header(c, 9, title(9).0, title(9).1)?;
    for (i, &k) in CAST.iter().enumerate() {
        let x = 32 + (i % 4) as i32 * 285;
        let y = 120 + (i / 4) as i32 * 307;
        panel(c, (x, y), (x + 274, y + 292))?;
        stars(c, (x + 4, y + 4), (x + 270, y + 195), 38, 100 + i as u64)?;
        sprite(c, k, (x + 137, y + 105), 75.0)?;
        line(c, vec![(x + 15, y + 198), (x + 259, y + 198)], color(k), 2)?;
        label(c, k.name(), (x + 15, y + 214), 20, color(k))?;
        label(c, k.description(), (x + 15, y + 249), 14, ICE)?;
    }
    Ok(())
}
fn clouds(c: &Canvas) -> DrawResult {
    header(c, 10, title(10).0, title(10).1)?;
    for i in 0..3 {
        let x = 32 + i * 380;
        panel(c, (x, 125), (x + 365, 724))?;
        label(
            c,
            ["Clear sky", "Thin clouds", "Snow clouds"][i as usize],
            (x + 16, 142),
            20,
            ICE,
        )?;
        stars(c, (x + 4, 178), (x + 360, 710), 90, 140 + i as u64)?;
        sprite(c, Kind::Santa, (x + 180, 360), 75.0)?;
        if i > 0 {
            cloud(c, (x + 140, 390), 105.0, RGBColor(54, 81, 105))?;
        }
        if i > 1 {
            cloud(c, (x + 220, 510), 125.0, RGBColor(78, 102, 125))?;
            cloud(c, (x + 100, 275), 100.0, RGBColor(78, 102, 125))?;
        }
    }
    Ok(())
}
fn mirage(c: &Canvas) -> DrawResult {
    header(c, 12, title(12).0, title(12).1)?;
    for i in 0..3 {
        let x = 32 + i * 380;
        panel(c, (x, 125), (x + 365, 725))?;
        stars(c, (x + 4, 180), (x + 360, 620), 65, 170 + i as u64)?;
        label(
            c,
            ["Still horizon", "Rippling light", "Distant colors"][i as usize],
            (x + 15, 142),
            20,
            ICE,
        )?;
        for j in 0..12 {
            let y = 450 + j * 16;
            let pts = (0..=40)
                .map(|q| {
                    let xx = x + 10 + q * 8;
                    let yy = y + ((q as f64 * 0.35 + i as f64).sin() * i as f64 * 4.0) as i32;
                    (xx, yy)
                })
                .collect();
            line(c, pts, [GRID, PINE, VIOLET][i as usize], 1)?;
        }
        sprite(c, Kind::Saucer, (x + 180, 345), 62.0)?;
        if i > 0 {
            sprite(c, Kind::Saucer, (x + 180, 468), 37.0)?;
        }
    }
    Ok(())
}
fn motion(c: &Canvas) -> DrawResult {
    header(c, 13, title(13).0, title(13).1)?;
    let kinds = [Kind::Santa, Kind::TicTac, Kind::Scout];
    for row in 0..2 {
        let a = (95, 145 + row * 280);
        let b = (1128, 365 + row * 280);
        gridplot(c, a, b, 10, 5)?;
        label(
            c,
            if row == 0 {
                "Vertical position"
            } else {
                "Speed"
            },
            (32, a.1 - 23),
            16,
            ICE,
        )?;
        let max = if row == 0 {
            60.0
        } else {
            kinds
                .iter()
                .flat_map(|&k| (0..=200).map(move |i| speed(k, i as f64 / 200.0)))
                .fold(0.0, f64::max)
                .ceil()
        };
        for &k in &kinds {
            let pts = (0..=200)
                .map(|i| {
                    let t = i as f64 / 200.0;
                    let v = if row == 0 {
                        position(k, t).y
                    } else {
                        speed(k, t)
                    };
                    (
                        a.0 + ((b.0 - a.0) as f64 * t) as i32,
                        b.1 - ((b.1 - a.1) as f64 * v / max) as i32,
                    )
                })
                .collect();
            line(c, pts, color(k), 3)?;
        }
        for i in 0..=5 {
            label(
                c,
                &format!("{:.0}", max * i as f64 / 5.0),
                (37, b.1 - (b.1 - a.1) * i / 5 - 8),
                13,
                DIM,
            )?;
        }
    }
    label(c, "Sequence time  0 to 1", (515, 650), 15, ICE)?;
    legend(c, 50, 692, &kinds)
}
fn profiles(c: &Canvas) -> DrawResult {
    header(c, 14, title(14).0, title(14).1)?;
    for (i, &k) in CAST.iter().enumerate() {
        let x = 32 + (i % 2) as i32 * 570;
        let y = 120 + (i / 2) as i32 * 155;
        panel(c, (x, y), (x + 554, y + 143))?;
        sprite(c, k, (x + 85, y + 70), 51.0)?;
        line(c, vec![(x + 155, y + 19), (x + 155, y + 124)], color(k), 2)?;
        label(c, k.name(), (x + 174, y + 32), 22, color(k))?;
        label(c, k.description(), (x + 174, y + 73), 17, ICE)?;
    }
    Ok(())
}
fn finale(c: &Canvas) -> DrawResult {
    header(c, 15, title(15).0, title(15).1)?;
    panel(c, (32, 120), (1168, 739))?;
    aurora(c, (35, 123), (1165, 675))?;
    stars(c, (37, 125), (1163, 675), 420, 2026)?;
    for (p, r) in [((960, 250), 78), ((960, 250), 90), ((960, 250), 103)] {
        ring(c, p, r, GRID, 2)?;
    }
    dot(c, (960, 250), 66, GOLD)?;
    for (p, r) in [((936, 225), 12), ((979, 263), 17), ((949, 280), 8)] {
        dot(c, p, r, RGBColor(235, 172, 79))?;
    }
    sprite(c, Kind::Mothership, (470, 245), 112.0)?;
    sprite(c, Kind::Scout, (635, 315), 28.0)?;
    sprite(c, Kind::Santa, (280, 415), 93.0)?;
    sprite(c, Kind::TicTac, (780, 170), 42.0)?;
    sprite(c, Kind::Triangle, (840, 470), 62.0)?;
    sprite(c, Kind::Rocket, (125, 480), 52.0)?;
    sprite(c, Kind::Saucer, (650, 490), 64.0)?;
    mountains(c, 728)?;
    label(c, "Thank you for exploring", (65, 556), 31, ICE)?;
    label(
        c,
        "Building Data Together  /  Rust season",
        (66, 599),
        18,
        MINT,
    )?;
    label(c, "SEASON COMPLETE", (66, 629), 14, GOLD)
}

pub fn route_postcard(c: &Canvas, route: &[Waypoint]) -> DrawResult {
    header(c, 11, title(11).0, title(11).1)?;
    let (a, b) = ((65, 143), (1135, 679));
    gridplot(c, a, b, 12, 6)?;
    let project = |lon: f64, lat: f64| {
        (
            a.0 + ((lon + 180.0) / 360.0 * (b.0 - a.0) as f64) as i32,
            b.1 - ((lat + 90.0) / 180.0 * (b.1 - a.1) as f64) as i32,
        )
    };
    let file = BufReader::new(File::open("data/world_110m.geojson")?);
    let world: serde_json::Value = serde_json::from_reader(file)?;
    if let Some(features) = world["features"].as_array() {
        for feature in features {
            let geom = &feature["geometry"];
            let coords = &geom["coordinates"];
            let polygons: Vec<&serde_json::Value> = if geom["type"] == "MultiPolygon" {
                coords
                    .as_array()
                    .map(|v| v.iter().collect())
                    .unwrap_or_default()
            } else {
                vec![coords]
            };
            for polygon in polygons {
                if let Some(rings) = polygon.as_array() {
                    for ring in rings {
                        if let Some(points) = ring.as_array() {
                            let mut prev: Option<f64> = None;
                            let mut segment = Vec::new();
                            for p in points {
                                if let (Some(lon), Some(lat)) = (p[0].as_f64(), p[1].as_f64()) {
                                    if prev.map_or(false, |v| (v - lon).abs() > 180.0) {
                                        line(c, std::mem::take(&mut segment), DIM, 1)?;
                                    }
                                    segment.push(project(lon, lat));
                                    prev = Some(lon);
                                }
                            }
                            line(c, segment, DIM, 1)?;
                        }
                    }
                }
            }
        }
    }
    let mut segment = Vec::new();
    let mut prev: Option<f64> = None;
    for p in route {
        if prev.map_or(false, |v| (v - p.longitude).abs() > 180.0) {
            line(c, std::mem::take(&mut segment), RED, 2)?;
        }
        segment.push(project(p.longitude, p.latitude));
        prev = Some(p.longitude);
    }
    line(c, segment, RED, 2)?;
    label(
        c,
        &format!("{} waypoints  /  Natural Earth boundaries", route.len()),
        (70, 704),
        17,
        ICE,
    )
}
