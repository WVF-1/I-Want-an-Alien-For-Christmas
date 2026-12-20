mod art;
mod figures;
mod model;
mod roc;

use model::{light_level, position, roll_degrees, scout_position, scout_speed, speed, Kind, CAST};
use plotters::prelude::*;
use rayon::prelude::*;
use serde::Serialize;
use std::{error::Error, fs, time::Instant};

const FILES: [&str; 15] = [
    "01_christmas_sky_premiere.png",
    "02_six_flight_moments.png",
    "03_craft_light_profiles.png",
    "04_close_formation.png",
    "05_north_pole_sky_scope.png",
    "06_flight_speed_stories.png",
    "07_flight_path_atlas.png",
    "08_mothership_arrival_cycle.png",
    "09_christmas_color_cast.png",
    "10_clouds_across_the_sky.png",
    "11_santa_route_postcard.png",
    "12_polar_mirage_gallery.png",
    "13_motion_through_time.png",
    "14_fictional_craft_profiles.png",
    "15_christmas_sky_finale.png",
];

#[derive(Serialize)]
struct Sample {
    craft: &'static str,
    instance: usize,
    sequence_time: f64,
    x_scene_units: f64,
    y_scene_units: f64,
    speed_scene_units_per_sequence: f64,
    beacon_light_level: f64,
    roll_degrees: f64,
}
fn sample(k: Kind, instance: usize, i: usize) -> Sample {
    let t = i as f64 / 200.0;
    let p = if k == Kind::Scout {
        scout_position(instance, t)
    } else {
        position(k, t)
    };
    Sample {
        craft: k.name(),
        instance,
        sequence_time: t,
        x_scene_units: p.x,
        y_scene_units: p.y,
        speed_scene_units_per_sequence: if k == Kind::Scout {
            scout_speed(instance, t)
        } else {
            speed(k, t)
        },
        beacon_light_level: light_level(k, t),
        roll_degrees: roll_degrees(k, t),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    fs::create_dir_all("figures")?;
    fs::create_dir_all("out")?;
    let route = model::read_route("data/santa_route.csv")?;
    for (i, name) in FILES.iter().enumerate() {
        let n = i + 1;
        let path = format!("figures/{name}");
        let root = BitMapBackend::new(&path, (1200, 800)).into_drawing_area();
        if n == 11 {
            figures::route_postcard(&root, &route)?;
        } else {
            figures::draw(&root, n)?;
        }
        root.present()?;
        println!("Wrote {path}");
    }
    let mut instances: Vec<(Kind, usize)> = CAST.iter().map(|&k| (k, 0)).collect();
    instances.extend([(Kind::Scout, 1), (Kind::Scout, 2)]);
    let rows: Vec<Sample> = instances
        .par_iter()
        .flat_map_iter(|&(k, instance)| (0..=200).map(move |i| sample(k, instance, i)))
        .collect();
    let sample_count = rows.len();
    let mut writer = csv::Writer::from_path("out/scene_positions.csv")?;
    for row in rows {
        writer.serialize(row)?;
    }
    writer.flush()?;
    roc::write_outputs()?;
    println!(
        "Wrote {} figures and {} scene samples in {:.2} s",
        FILES.len() + 2,
        sample_count,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
