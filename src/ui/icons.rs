//! Monochrome 24-unit paths, scaled in points for Windows DPI changes.
use super::INK;
use eframe::egui::*;
use std::f32::consts::PI;

#[derive(Clone, Copy)]
pub enum Icon {
    Terminal,
    Sliders,
    History,
    Folder,
    Book,
    Link,
    Reload,
    Flash,
    Layers,
    Eye,
    EyeOff,
    Backup,
    Close,
}

impl Icon {
    pub fn draw(self, ui: &Ui, center: Pos2, size: f32) {
        let painter = ui.painter();
        let scale = size / 24.;
        let pt = |x, y| center + vec2(x - 12., y - 12.) * scale;
        let rect = |x, y, w, h| Rect::from_min_size(pt(x, y), vec2(w, h) * scale);
        let stroke = Stroke::new((1.85 * scale).clamp(1.35, 1.8), INK);
        let line = |xy: &[(f32, f32)]| {
            painter.add(Shape::line(
                xy.iter().map(|&(x, y)| pt(x, y)).collect(),
                stroke,
            ));
        };
        let arc = |start: f32, end: f32| {
            let points = (0..=28)
                .map(|i| {
                    let a = start + (end - start) * i as f32 / 28.;
                    pt(12. + 9.5 * a.cos(), 12. + 9.5 * a.sin())
                })
                .collect();
            painter.add(Shape::line(points, stroke));
        };
        match self {
            Self::Terminal => {
                painter.rect_filled(rect(0., 0., 24., 24.), 6, INK);
                painter.add(Shape::line(
                    vec![pt(6., 8.), pt(10.5, 11.5), pt(6., 15.)],
                    (1.8, Color32::WHITE),
                ));
                painter.line_segment([pt(13., 16.), pt(18., 16.)], (1.8, Color32::WHITE));
            }
            Self::Sliders => {
                for (x, y) in [(8., 5.), (16., 12.), (10., 19.)] {
                    line(&[(2., y), (x - 2.4, y)]);
                    line(&[(x + 2.4, y), (22., y)]);
                    painter.circle_stroke(pt(x, y), 2.4 * scale, stroke);
                }
            }
            Self::History => {
                arc(-0.86 * PI, 0.88 * PI);
                line(&[(2.5, 3.), (2.5, 8.), (7.5, 8.)]);
                line(&[(12., 7.), (12., 12.), (16., 15.)]);
            }
            Self::Folder => line(&[
                (2., 6.),
                (2.5, 4.5),
                (4., 4.),
                (9., 4.),
                (12., 7.),
                (20., 7.),
                (21.5, 7.5),
                (22., 9.),
                (22., 18.),
                (21.5, 19.5),
                (20., 20.),
                (4., 20.),
                (2.5, 19.5),
                (2., 18.),
                (2., 6.),
            ]),
            Self::Book => {
                for side in [-1., 1.] {
                    let outer = 12. + 10. * side;
                    line(&[
                        (12., 21.),
                        (12., 6.),
                        (12. + 3. * side, 4.),
                        (outer - 1. * side, 4.),
                        (outer, 5.),
                        (outer, 19.),
                        (12. + 3. * side, 19.),
                        (12., 21.),
                    ]);
                }
            }
            Self::Link => {
                line(&[(5., 19.), (19., 5.)]);
                line(&[(7., 5.), (19., 5.), (19., 17.)]);
            }
            Self::Reload => {
                arc(-PI, -0.15 * PI);
                arc(0., 0.85 * PI);
                line(&[(21., 2.), (21., 8.), (15., 8.)]);
                line(&[(3., 22.), (3., 16.), (9., 16.)]);
            }
            Self::Flash => line(&[
                (14., 1.),
                (3., 14.),
                (12., 14.),
                (10., 23.),
                (21., 10.),
                (12., 10.),
                (14., 1.),
            ]),
            Self::Layers => {
                line(&[(12., 1.), (1., 7.), (12., 13.), (23., 7.), (12., 1.)]);
                for y in [12., 17.] {
                    line(&[(1., y), (12., y + 6.), (23., y)]);
                }
            }
            Self::Eye | Self::EyeOff => {
                for dir in [-1., 1.] {
                    let points = (0..=24)
                        .map(|i| {
                            let t = PI * i as f32 / 24.;
                            pt(1. + 22. * i as f32 / 24., 12. + dir * 7. * t.sin())
                        })
                        .collect();
                    painter.add(Shape::line(points, stroke));
                }
                painter.circle_stroke(center, 3.2 * scale, stroke);
                if matches!(self, Self::EyeOff) {
                    line(&[(2., 2.), (22., 22.)]);
                }
            }
            Self::Backup => {
                line(&[
                    (12., 1.),
                    (3., 4.),
                    (3., 12.),
                    (4., 16.),
                    (7., 19.),
                    (12., 22.),
                    (17., 19.),
                    (20., 16.),
                    (21., 12.),
                    (21., 4.),
                    (12., 1.),
                ]);
                line(&[(8., 11.), (11., 14.), (16., 9.)]);
            }
            Self::Close => {
                line(&[(6., 6.), (18., 18.)]);
                line(&[(6., 18.), (18., 6.)]);
            }
        }
    }
}
