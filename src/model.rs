use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Santa,
    TicTac,
    Saucer,
    Mothership,
    Triangle,
    Rocket,
    Scout,
    Bird,
}

pub const CAST: [Kind; 8] = [
    Kind::Santa,
    Kind::TicTac,
    Kind::Saucer,
    Kind::Mothership,
    Kind::Triangle,
    Kind::Rocket,
    Kind::Scout,
    Kind::Bird,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Santa => "Santa",
            Self::TicTac => "Tic-tac",
            Self::Saucer => "Flying saucer",
            Self::Mothership => "Mothership",
            Self::Triangle => "Triangle",
            Self::Rocket => "Rocket",
            Self::Scout => "Scout",
            Self::Bird => "Snowbird",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Santa => "The returning sleigh",
            Self::TicTac => "A smooth pearl capsule",
            Self::Saucer => "A dome with a glowing rim",
            Self::Mothership => "A home for roaming scouts",
            Self::Triangle => "A quiet three point craft",
            Self::Rocket => "A festive vertical streak",
            Self::Scout => "A small violet companion",
            Self::Bird => "A pair of beating wings",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Authored paths on a fictional stage, in scene units. Time runs from 0 to 1.
pub fn position(kind: Kind, t: f64) -> Point {
    let a = TAU * t;
    let (x, y) = match kind {
        Kind::Santa => (7.0 + 86.0 * t, 35.0 + 5.0 * (a * 1.5).sin()),
        Kind::TicTac => (92.0 - 82.0 * t, 48.0 + 4.0 * (a * 2.0).sin()),
        Kind::Saucer => (49.0 + 30.0 * (a + 0.5).cos(), 32.0 + 13.0 * (a + 0.5).sin()),
        Kind::Mothership => (52.0 + 8.0 * (a * 0.5).sin(), 48.0 + 2.0 * a.cos()),
        Kind::Triangle => (10.0 + 78.0 * t, 22.0 + 6.0 * (a * 1.2).sin()),
        Kind::Rocket => (22.0 + 12.0 * t, 8.0 + 48.0 * t),
        Kind::Scout => return scout_position(0, t),
        Kind::Bird => (12.0 + 60.0 * t, 15.0 + 3.0 * (a * 5.0).sin()),
    };
    Point { x, y }
}

/// Three fictional scouts leave their hangar on staggered excursions.
pub fn scout_position(instance: usize, t: f64) -> Point {
    let m = position(Kind::Mothership, t);
    let starts = [0.0, 0.12, 0.24];
    let ends = [1.0, 0.88, 0.76];
    let offsets = [0.0, -3.0, 3.0];
    let u = ((t - starts[instance]) / (ends[instance] - starts[instance])).clamp(0.0, 1.0);
    let a = TAU * u;
    let excursion = (a * 0.5).sin().powi(2);
    Point {
        x: m.x + offsets[instance] + 27.0 * excursion * (a + instance as f64 * 1.9).cos(),
        y: m.y - 18.0 * excursion + 5.0 * excursion * (a + instance as f64 * 1.9).sin(),
    }
}

pub fn scout_speed(instance: usize, t: f64) -> f64 {
    let lo = (t - 0.0001).max(0.0);
    let hi = (t + 0.0001).min(1.0);
    let a = scout_position(instance, lo);
    let b = scout_position(instance, hi);
    (b.x - a.x).hypot(b.y - a.y) / (hi - lo)
}

pub fn speed(kind: Kind, t: f64) -> f64 {
    let lo = (t - 0.0001).max(0.0);
    let hi = (t + 0.0001).min(1.0);
    let a = position(kind, lo);
    let b = position(kind, hi);
    (b.x - a.x).hypot(b.y - a.y) / (hi - lo)
}

/// Authored visual rhythms, measured in cycles per complete scene sequence.
pub fn beacon_cycles(kind: Kind) -> f64 {
    match kind {
        Kind::Santa => 2.0,
        Kind::TicTac => 1.0,
        Kind::Saucer => 5.0,
        Kind::Mothership => 3.0,
        Kind::Triangle => 4.0,
        Kind::Rocket => 7.0,
        Kind::Scout => 6.0,
        Kind::Bird => 1.0,
    }
}

pub fn light_level(kind: Kind, t: f64) -> f64 {
    let phase = TAU * beacon_cycles(kind) * t;
    0.25 + 0.75 * (0.5 + 0.5 * phase.cos())
}

/// An artistic bank angle for the fictional scene, in degrees.
pub fn roll_degrees(kind: Kind, t: f64) -> f64 {
    let amplitude = match kind {
        Kind::Santa => 8.0,
        Kind::TicTac => 3.0,
        Kind::Saucer => 18.0,
        Kind::Mothership => 5.0,
        Kind::Triangle => 25.0,
        Kind::Rocket => 2.0,
        Kind::Scout => 32.0,
        Kind::Bird => 20.0,
    };
    amplitude * (TAU * t * 2.0).sin()
}

#[derive(serde::Deserialize)]
pub struct Waypoint {
    pub sequence: usize,
    pub waypoint: String,
    pub latitude: f64,
    pub longitude: f64,
    pub arrival_hours_after_departure: f64,
}

pub fn read_route(path: &str) -> Result<Vec<Waypoint>, Box<dyn std::error::Error>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut points = Vec::new();
    for item in reader.deserialize() {
        let p: Waypoint = item?;
        if p.sequence != points.len()
            || p.waypoint.trim().is_empty()
            || !p.latitude.is_finite()
            || !p.longitude.is_finite()
            || !(-90.0..=90.0).contains(&p.latitude)
            || !(-180.0..=180.0).contains(&p.longitude)
            || !p.arrival_hours_after_departure.is_finite()
        {
            return Err("Invalid waypoint in Santa route".into());
        }
        if let Some(previous) = points.last() {
            let previous: &Waypoint = previous;
            if p.arrival_hours_after_departure < previous.arrival_hours_after_departure {
                return Err("Santa route arrival times must be ordered".into());
            }
        }
        points.push(p);
    }
    if points.len() < 2 {
        return Err("The Santa route needs at least two waypoints".into());
    }
    Ok(points)
}
