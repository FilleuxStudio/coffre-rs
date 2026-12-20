//! Icones vectorielles dessinees a la main (aucune police d'icones, aucun fichier image) :
//! elles restent nettes a toutes les tailles et appartiennent entierement au projet.

use eframe::egui::{pos2, Color32, Painter, Rect, Shape, Stroke};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Eye,
    EyeOff,
    Copy,
    Trash,
    Dice,
    Plus,
    Save,
    Lock,
    Key,
}

fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    (0..=18)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 18.0;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

/// Dessine `icon` dans `rect` (coordonnees internes normalisees de 0 a 1).
pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let w = rect.width();
    let st = Stroke::new((w / 11.0).max(1.3), color);
    let pt = |x: f32, y: f32| pos2(rect.min.x + x * rect.width(), rect.min.y + y * rect.height());
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| pt(x, y)).collect(), st));
    };
    let boxr = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        p.rect_stroke(Rect::from_min_max(pt(x0, y0), pt(x1, y1)), r, st);
    };

    match icon {
        Icon::Eye | Icon::EyeOff => {
            let lens = |sign: f32| -> Vec<(f32, f32)> {
                (0..=16)
                    .map(|i| {
                        let t = -1.0 + 2.0 * i as f32 / 16.0;
                        (0.5 + 0.46 * t, 0.5 + sign * 0.27 * (1.0 - t * t))
                    })
                    .collect()
            };
            line(&lens(-1.0));
            line(&lens(1.0));
            p.circle_stroke(pt(0.5, 0.5), 0.13 * w, st);
            if icon == Icon::EyeOff {
                line(&[(0.14, 0.88), (0.86, 0.12)]);
            }
        }
        Icon::Copy => {
            boxr(0.14, 0.32, 0.64, 0.90, 2.0);
            line(&[(0.36, 0.32), (0.36, 0.10), (0.86, 0.10), (0.86, 0.68), (0.64, 0.68)]);
        }
        Icon::Trash => {
            line(&[(0.16, 0.26), (0.84, 0.26)]);
            line(&[(0.38, 0.26), (0.38, 0.12), (0.62, 0.12), (0.62, 0.26)]);
            line(&[(0.25, 0.26), (0.31, 0.90), (0.69, 0.90), (0.75, 0.26)]);
            line(&[(0.43, 0.42), (0.45, 0.76)]);
            line(&[(0.57, 0.42), (0.55, 0.76)]);
        }
        Icon::Dice => {
            boxr(0.12, 0.12, 0.88, 0.88, 2.0);
            for (x, y) in [(0.32, 0.32), (0.68, 0.32), (0.5, 0.5), (0.32, 0.68), (0.68, 0.68)] {
                p.circle_filled(pt(x, y), 0.065 * w, color);
            }
        }
        Icon::Plus => {
            line(&[(0.5, 0.14), (0.5, 0.86)]);
            line(&[(0.14, 0.5), (0.86, 0.5)]);
        }
        Icon::Save => {
            line(&[(0.5, 0.10), (0.5, 0.62)]);
            line(&[(0.28, 0.42), (0.5, 0.64), (0.72, 0.42)]);
            line(&[(0.14, 0.66), (0.14, 0.88), (0.86, 0.88), (0.86, 0.66)]);
        }
        Icon::Lock => {
            boxr(0.2, 0.46, 0.8, 0.90, 3.0);
            let mut sh = vec![(0.32, 0.46), (0.32, 0.32)];
            sh.extend(arc(0.5, 0.32, 0.18, PI, 2.0 * PI));
            sh.extend([(0.68, 0.32), (0.68, 0.46)]);
            line(&sh);
            p.circle_filled(pt(0.5, 0.68), 0.06 * w, color);
        }
        Icon::Key => {
            p.circle_stroke(pt(0.30, 0.70), 0.19 * w, st);
            line(&[(0.43, 0.57), (0.88, 0.12)]);
            line(&[(0.72, 0.28), (0.82, 0.38)]);
            line(&[(0.62, 0.38), (0.70, 0.46)]);
        }
    }
}
