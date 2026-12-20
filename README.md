# I Want an Alien for Christmas

**Building Data Together**

The final illustrated project of the Rust season

The North Pole sky fills with a sleigh, a pearl colored tic-tac, a flying saucer, a triangular craft, a rocket and a mothership releasing three small scouts. This Rust project turns their fictional flight paths into 15 Christmas illustrations and motion charts, followed by two statistical ROC illustrations.

## Run the project

Install Rust and Cargo, then open a terminal in this repository and run

```powershell
cargo run --release
```

The program writes 17 PNGs to `figures/` and a table of 2,010 authored scene samples to `out/scene_positions.csv`, along with the ROC data described below. The included figures can be viewed immediately. The first build downloads the Cargo dependencies. Run the command from the repository root so the bundled data files are available.

## Explore the figures

1. [Christmas Sky Premiere](figures/01_christmas_sky_premiere.png) introduces the cast.
2. [Six Flight Moments](figures/02_six_flight_moments.png) shows snapshots of the authored sequence.
3. [Craft Light Profiles](figures/03_craft_light_profiles.png) shows each visitor’s fictional beacon rhythm around its portrait.
4. [Close Formation](figures/04_close_formation.png) illustrates neighboring and crossing paths.
5. [North Pole Sky Scope](figures/05_north_pole_sky_scope.png) presents the cast in a decorative circular display.
6. [Flight Speed Stories](figures/06_flight_speed_stories.png) compares speeds along the paths.
7. [Flight Path Atlas](figures/07_flight_path_atlas.png) draws the full authored paths.
8. [Mothership Arrival Cycle](figures/08_mothership_arrival_cycle.png) follows the scout from its hangar and back.
9. [Christmas Color Cast](figures/09_christmas_color_cast.png) is the illustrated character gallery.
10. [Clouds Across the Sky](figures/10_clouds_across_the_sky.png) studies layered winter scenery.
11. [Santa Route Postcard](figures/11_santa_route_postcard.png) plots the previous project’s waypoints.
12. [Polar Mirage Gallery](figures/12_polar_mirage_gallery.png) explores shimmering colors.
13. [Motion Through Time](figures/13_motion_through_time.png) plots vertical position and speed.
14. [Fictional Craft Profiles](figures/14_fictional_craft_profiles.png) collects the design notes.
15. [Christmas Sky Finale](figures/15_christmas_sky_finale.png) celebrates the completed season.
16. [Detection ROC](figures/16_detection_roc.png) compares fictional object scores with background scores.
17. [Classification ROC](figures/17_classification_roc.png) compares Santa, UFO, bird and rocket scores using one class against the rest.

## ROC illustrations

The ROC examples use 2,400 seeded synthetic examples. The detection plot sweeps a score threshold over 1,600 fictional objects and 800 background examples. The classification plot uses 400 examples per object class and excludes background. UFO combines the tic-tac, saucer, mothership, triangle and scout designs. The diagonal represents chance ranking, and AUC is the area under each empirical curve.

Scores are generated using the known fictional labels to create overlapping distributions. These plots illustrate ROC interpretation and do not measure the performance of a trained classifier or radar system.

- `out/roc_synthetic_scores.csv` contains the generated labels and scores.
- `out/roc_curves.csv` contains thresholds and rates for each curve. The initial point has an empty threshold.
- `out/roc_auc.csv` contains the computed areas and example counts.

## How the exhibit works

- `src/model.rs` defines the cast and their paths over a normalized sequence from 0 to 1. Three scouts leave and return to the mothership on staggered schedules. The CSV’s `instance` column distinguishes the scouts.
- `src/art.rs` draws the sprites, stars, aurora ribbons, trees and consistent Christmas and alien palette.
- `src/figures.rs` composes the illustrations and charts with Plotters.
- `src/main.rs` renders the figures and uses Rayon to sample the paths in parallel. The exported speed is the magnitude of the change in scene position per unit of sequence time. Beacon light level and roll angle are additional authored visual variables.

The scene uses arbitrary units and authored positions. The circular display and mirages are illustrations. This version does not simulate radar signals, detection, tracking or classification. The figures therefore tell an artistic flight story and do not establish radar performance.

## Santa’s route and map

`data/santa_route.csv` is the waypoint export from [Scheduling Santa’s Route](https://github.com/WVF-1/Scheduling-Santa-s-Route). Figure 11 draws the waypoint sequence on a flat world map and breaks lines at the date line. The boundaries in `data/world_110m.geojson` come from [Natural Earth](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_admin_0_countries.geojson), whose [terms](https://www.naturalearthdata.com/about/terms-of-use/) place the data in the public domain. Made with Natural Earth.

## A note from the season

The Christmas Lights project explored patterns in a familiar holiday scene. Cloud Cover Prediction added a forecast and a closer look at uncertainty. Santa’s Route brought optimization to the North Pole handoff. This closing exhibit brings the characters together in a shared visual world and leaves readers with a reproducible Rust project.
