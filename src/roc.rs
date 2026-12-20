//! Statistical illustrations using authored scores. No radar signals or observations are used.
use crate::art::*;
use plotters::{
    prelude::{BitMapBackend, IntoDrawingArea},
    style::RGBColor,
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{error::Error, f64::consts::TAU};

const CLASSES: [&str; 4] = ["Santa", "UFO", "Bird", "Rocket"];
const COLORS: [RGBColor; 4] = [RED, VIOLET, BLUE, GOLD];
const SEED: u64 = 20261225;

struct Example {
    class: Option<usize>,
    detection_score: f64,
    class_scores: Option<[f64; 4]>,
}

#[derive(Clone, Copy)]
struct RocPoint {
    threshold: Option<f64>,
    fpr: f64,
    tpr: f64,
}

fn normal(rng: &mut StdRng) -> f64 {
    let u = rng.gen_range(f64::MIN_POSITIVE..1.0);
    let v = rng.gen_range(0.0..1.0);
    (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
}

fn examples() -> Vec<Example> {
    let mut rng = StdRng::seed_from_u64(SEED);
    let mut data = Vec::new();
    for class in 0..4 {
        for _ in 0..400 {
            // These distributions are chosen for illustration and use the known label.
            let mean = [1.05, 0.75, 0.15, 1.2][class];
            let raw = mean + normal(&mut rng);
            let detection_score = 1.0 / (1.0 + (-raw).exp());
            let mut logits = [0.0; 4];
            for value in &mut logits {
                *value = 1.1 * normal(&mut rng);
            }
            logits[class] += 2.1;
            // Some fictional UFO scores resemble another class, creating overlap.
            if class == 1 && rng.gen_bool(0.22) {
                let other = if rng.gen_bool(0.5) { 0 } else { 2 };
                logits[class] -= 0.8;
                logits[other] += 1.1;
            }
            let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut scores = logits.map(|x| (x - max).exp());
            let sum: f64 = scores.iter().sum();
            for score in &mut scores {
                *score /= sum;
            }
            data.push(Example {
                class: Some(class),
                detection_score,
                class_scores: Some(scores),
            });
        }
    }
    for _ in 0..800 {
        let raw = -0.7 + normal(&mut rng);
        data.push(Example {
            class: None,
            detection_score: 1.0 / (1.0 + (-raw).exp()),
            class_scores: None,
        });
    }
    data
}

/// Sweep scores in descending order, advancing all equal scores together.
fn curve(mut scores: Vec<(f64, bool)>) -> Vec<RocPoint> {
    let positives = scores.iter().filter(|(_, positive)| *positive).count();
    let negatives = scores.len() - positives;
    assert!(positives > 0 && negatives > 0);
    scores.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut points = vec![RocPoint {
        threshold: None,
        fpr: 0.0,
        tpr: 0.0,
    }];
    let (mut tp, mut fp, mut i) = (0usize, 0usize, 0usize);
    while i < scores.len() {
        let threshold = scores[i].0;
        while i < scores.len() && scores[i].0 == threshold {
            if scores[i].1 {
                tp += 1;
            } else {
                fp += 1;
            }
            i += 1;
        }
        points.push(RocPoint {
            threshold: Some(threshold),
            fpr: fp as f64 / negatives as f64,
            tpr: tp as f64 / positives as f64,
        });
    }
    points
}

fn auc(points: &[RocPoint]) -> f64 {
    points
        .windows(2)
        .map(|p| (p[1].fpr - p[0].fpr) * (p[1].tpr + p[0].tpr) / 2.0)
        .sum()
}

fn xy(fpr: f64, tpr: f64) -> XY {
    (100 + (702.0 * fpr) as i32, 640 - (475.0 * tpr) as i32)
}

fn axes(c: &Canvas) -> DrawResult {
    panel(c, (100, 165), (802, 640))?;
    for i in 0..=5 {
        let v = i as f64 / 5.0;
        let (x, y) = xy(v, v);
        line(c, vec![(x, 165), (x, 640)], GRID, 1)?;
        line(c, vec![(100, y), (802, y)], GRID, 1)?;
        label(c, &format!("{v:.1}"), (x - 12, 648), 15, DIM)?;
        label(c, &format!("{v:.1}"), (58, y - 8), 15, DIM)?;
    }
    for i in 0..20 {
        let a = i as f64 / 20.0;
        let b = (i as f64 + 0.55) / 20.0;
        line(c, vec![xy(a, a), xy(b, b)], DIM, 2)?;
    }
    label(c, "True positive rate", (100, 132), 17, ICE)?;
    label(c, "False positive rate", (370, 683), 17, ICE)?;
    Ok(())
}

fn draw_curve(c: &Canvas, points: &[RocPoint], col: RGBColor) -> DrawResult {
    line(c, points.iter().map(|p| xy(p.fpr, p.tpr)).collect(), col, 3)
}

fn detection_plot(points: &[RocPoint]) -> DrawResult {
    let root = BitMapBackend::new("figures/16_detection_roc.png", (1200, 800)).into_drawing_area();
    header(
        &root,
        16,
        "Detection ROC",
        "Synthetic target and background scores  /  no measured radar data",
    )?;
    axes(&root)?;
    draw_curve(&root, points, MINT)?;
    let chosen = points
        .iter()
        .filter(|p| p.threshold.is_some())
        .min_by(|a, b| {
            (a.threshold.unwrap() - 0.65)
                .abs()
                .total_cmp(&(b.threshold.unwrap() - 0.65).abs())
        })
        .unwrap();
    let p = xy(chosen.fpr, chosen.tpr);
    dot(&root, p, 7, GOLD)?;
    ring(&root, p, 11, GOLD, 2)?;
    panel(&root, (846, 130), (1168, 711))?;
    label(&root, "TARGET VS BACKGROUND", (866, 151), 15, MINT)?;
    label(
        &root,
        &format!("AUC {:.3}", auc(points)),
        (866, 185),
        31,
        ICE,
    )?;
    line(&root, vec![(866, 240), (1145, 240)], GRID, 1)?;
    label(&root, "1,600 target examples", (866, 259), 17, ICE)?;
    label(&root, "800 background examples", (866, 289), 17, ICE)?;
    label(&root, "Target includes all four", (866, 337), 16, DIM)?;
    label(&root, "fictional object classes.", (866, 360), 16, DIM)?;
    dot(&root, (874, 418), 6, GOLD)?;
    label(&root, "Example threshold", (890, 407), 18, GOLD)?;
    label(
        &root,
        &format!("Score {:.3}", chosen.threshold.unwrap()),
        (866, 440),
        17,
        ICE,
    )?;
    label(
        &root,
        &format!("TPR {:.3}   FPR {:.3}", chosen.tpr, chosen.fpr),
        (866, 470),
        17,
        ICE,
    )?;
    line(&root, vec![(866, 521), (1145, 521)], GRID, 1)?;
    label(&root, "Dashed line  /  chance", (866, 543), 16, DIM)?;
    label(&root, "Scores are generated", (866, 588), 16, DIM)?;
    label(&root, "from known labels.", (866, 611), 16, DIM)?;
    root.present()?;
    Ok(())
}

fn classification_plot(curves: &[Vec<RocPoint>]) -> DrawResult {
    let root =
        BitMapBackend::new("figures/17_classification_roc.png", (1200, 800)).into_drawing_area();
    header(
        &root,
        17,
        "Classification ROC",
        "Synthetic class scores  /  each object class against the other three",
    )?;
    axes(&root)?;
    for (points, col) in curves.iter().zip(COLORS) {
        draw_curve(&root, points, col)?;
    }
    panel(&root, (846, 130), (1168, 711))?;
    label(&root, "ONE VS REST", (866, 151), 16, MINT)?;
    for i in 0..4 {
        let y = 192 + i as i32 * 83;
        line(&root, vec![(867, y + 11), (899, y + 11)], COLORS[i], 4)?;
        label(&root, CLASSES[i], (911, y), 21, ICE)?;
        label(
            &root,
            &format!("AUC {:.3}", auc(&curves[i])),
            (912, y + 30),
            16,
            COLORS[i],
        )?;
    }
    line(&root, vec![(866, 541), (1145, 541)], GRID, 1)?;
    label(&root, "400 examples per class", (866, 560), 17, ICE)?;
    label(&root, "UFO groups the fictional", (866, 602), 16, DIM)?;
    label(&root, "alien craft designs.", (866, 625), 16, DIM)?;
    root.present()?;
    Ok(())
}

pub fn write_outputs() -> Result<(), Box<dyn Error>> {
    let data = examples();
    let detection = curve(
        data.iter()
            .map(|e| (e.detection_score, e.class.is_some()))
            .collect(),
    );
    let classes: Vec<Vec<RocPoint>> = (0..4)
        .map(|class| {
            curve(
                data.iter()
                    .filter_map(|e| {
                        e.class_scores
                            .map(|scores| (scores[class], e.class == Some(class)))
                    })
                    .collect(),
            )
        })
        .collect();
    detection_plot(&detection)?;
    classification_plot(&classes)?;

    let mut scores = csv::Writer::from_path("out/roc_synthetic_scores.csv")?;
    scores.write_record([
        "true_class",
        "detection_score",
        "santa_score",
        "ufo_score",
        "bird_score",
        "rocket_score",
    ])?;
    for e in &data {
        let mut row = vec![
            e.class.map_or("Background", |i| CLASSES[i]).to_string(),
            e.detection_score.to_string(),
        ];
        if let Some(values) = e.class_scores {
            row.extend(values.map(|v| v.to_string()));
        } else {
            row.extend((0..4).map(|_| String::new()));
        }
        scores.write_record(row)?;
    }
    scores.flush()?;
    let mut points = csv::Writer::from_path("out/roc_curves.csv")?;
    points.write_record([
        "curve",
        "threshold",
        "false_positive_rate",
        "true_positive_rate",
    ])?;
    let mut summary = csv::Writer::from_path("out/roc_auc.csv")?;
    summary.write_record(["curve", "auc", "positives", "negatives"])?;
    for (name, values, positives, negatives) in
        std::iter::once(("Detection", &detection, 1600, 800))
            .chain((0..4).map(|i| (CLASSES[i], &classes[i], 400, 1200)))
    {
        summary.write_record([
            name,
            &format!("{:.6}", auc(values)),
            &positives.to_string(),
            &negatives.to_string(),
        ])?;
        for p in values {
            points.write_record([
                name.to_string(),
                p.threshold.map_or_else(String::new, |v| v.to_string()),
                p.fpr.to_string(),
                p.tpr.to_string(),
            ])?;
        }
    }
    points.flush()?;
    summary.flush()?;
    println!("Wrote figures/16_detection_roc.png and figures/17_classification_roc.png");
    Ok(())
}
