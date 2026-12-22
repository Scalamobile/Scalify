//! Vector icons drawn with the painter, so they look identical on every platform
//! (no dependence on emoji fonts).
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Prev,
    Next,
    Shuffle,
    Repeat,
    Home,
    Search,
    Library,
    Heart,
    HeartFilled,
    Volume,
    Mute,
    Plus,
    Back,
    ChevronDown,
    More,
    Clock,
    Queue,
}

pub fn paint(p: &Painter, icon: Icon, rect: Rect, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let w = (s * 0.09).max(1.4);
    let stroke = Stroke::new(w, color);
    let at = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);

    match icon {
        Icon::Play => {
            p.add(Shape::convex_polygon(
                vec![at(-0.22, -0.32), at(0.34, 0.0), at(-0.22, 0.32)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            for x in [-0.17, 0.17] {
                p.rect_filled(Rect::from_center_size(at(x, 0.0), vec2(s * 0.14, s * 0.6)), 1.5, color);
            }
        }
        Icon::Prev | Icon::Next => {
            let d = if icon == Icon::Next { 1.0 } else { -1.0 };
            p.add(Shape::convex_polygon(
                vec![at(-0.25 * d, -0.28), at(0.2 * d, 0.0), at(-0.25 * d, 0.28)],
                color,
                Stroke::NONE,
            ));
            p.rect_filled(Rect::from_center_size(at(0.27 * d, 0.0), vec2(s * 0.09, s * 0.56)), 1.0, color);
        }
        Icon::Shuffle => {
            p.line_segment([at(-0.35, -0.22), at(0.3, 0.22)], stroke);
            p.line_segment([at(-0.35, 0.22), at(0.3, -0.22)], stroke);
            arrow_head(p, at(0.36, 0.22), 0.0, s * 0.14, stroke);
            arrow_head(p, at(0.36, -0.22), 0.0, s * 0.14, stroke);
        }
        Icon::Repeat => {
            let r = Rect::from_center_size(c, vec2(s * 0.7, s * 0.44));
            p.rect_stroke(r, s * 0.12, stroke, egui::StrokeKind::Middle);
            arrow_head(p, pos2(r.center().x + s * 0.06, r.top()), 0.0, s * 0.12, stroke);
        }
        Icon::Home => {
            let pts = vec![
                at(0.0, -0.38),
                at(0.36, -0.06),
                at(0.36, 0.36),
                at(0.1, 0.36),
                at(0.1, 0.1),
                at(-0.1, 0.1),
                at(-0.1, 0.36),
                at(-0.36, 0.36),
                at(-0.36, -0.06),
            ];
            p.add(Shape::closed_line(pts, stroke));
        }
        Icon::Search => {
            p.circle_stroke(at(-0.07, -0.07), s * 0.25, stroke);
            p.line_segment([at(0.12, 0.12), at(0.36, 0.36)], Stroke::new(w * 1.3, color));
        }
        Icon::Library => {
            p.line_segment([at(-0.3, -0.34), at(-0.3, 0.34)], stroke);
            p.line_segment([at(-0.08, -0.34), at(-0.08, 0.34)], stroke);
            p.line_segment([at(0.12, -0.32), at(0.34, 0.33)], stroke);
        }
        Icon::Heart | Icon::HeartFilled => {
            let pts: Vec<Pos2> = (0..48)
                .map(|i| {
                    let t = i as f32 / 48.0 * TAU;
                    let x = 16.0 * t.sin().powi(3);
                    let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                    at(x / 40.0, -y / 40.0 + 0.04)
                })
                .collect();
            if icon == Icon::HeartFilled {
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(at(0.0, 0.02), color);
                for &pt in &pts {
                    mesh.colored_vertex(pt, color);
                }
                let n = pts.len() as u32;
                for i in 0..n {
                    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
                }
                p.add(mesh);
            } else {
                p.add(Shape::closed_line(pts, stroke));
            }
        }
        Icon::Volume | Icon::Mute => {
            p.add(Shape::convex_polygon(
                vec![at(-0.36, -0.12), at(-0.18, -0.12), at(0.02, -0.32), at(0.02, 0.32), at(-0.18, 0.12), at(-0.36, 0.12)],
                color,
                Stroke::NONE,
            ));
            if icon == Icon::Volume {
                arc(p, at(0.02, 0.0), s * 0.18, -PI / 4.0, PI / 4.0, stroke);
                arc(p, at(0.02, 0.0), s * 0.32, -PI / 4.0, PI / 4.0, stroke);
            } else {
                p.line_segment([at(0.14, -0.12), at(0.38, 0.12)], stroke);
                p.line_segment([at(0.14, 0.12), at(0.38, -0.12)], stroke);
            }
        }
        Icon::Plus => {
            p.line_segment([at(-0.3, 0.0), at(0.3, 0.0)], stroke);
            p.line_segment([at(0.0, -0.3), at(0.0, 0.3)], stroke);
        }
        Icon::Back => {
            p.add(Shape::line(vec![at(0.12, -0.3), at(-0.18, 0.0), at(0.12, 0.3)], stroke));
        }
        Icon::ChevronDown => {
            p.add(Shape::line(vec![at(-0.3, -0.12), at(0.0, 0.18), at(0.3, -0.12)], stroke));
        }
        Icon::More => {
            for x in [-0.25, 0.0, 0.25] {
                p.circle_filled(at(x, 0.0), s * 0.06, color);
            }
        }
        Icon::Clock => {
            p.circle_stroke(c, s * 0.32, stroke);
            p.add(Shape::line(vec![at(0.0, -0.18), at(0.0, 0.0), at(0.13, 0.08)], stroke));
        }
        Icon::Queue => {
            for y in [-0.24, 0.0, 0.24] {
                p.line_segment([at(-0.34, y), at(0.2, y)], stroke);
            }
            p.circle_filled(at(0.3, 0.24), s * 0.07, color);
        }
    }
}

fn arrow_head(p: &Painter, tip: Pos2, angle: f32, len: f32, stroke: Stroke) {
    for da in [PI - 0.6, PI + 0.6] {
        let a = angle + da;
        p.line_segment([tip, tip + vec2(a.cos(), a.sin()) * len], stroke);
    }
}

fn arc(p: &Painter, center: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) {
    let pts = (0..=16)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 16.0;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(Shape::line(pts, stroke));
}
