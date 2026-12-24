use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{Rect, Shape, Stroke};

use crate::ui::icons::Icon;
use crate::ui::icons::pen::{Pen, arc};

impl Pen<'_> {
    pub(super) fn draw(&self, icon: Icon) {
        match icon {
            Icon::Menu => {
                self.line(&[(4.0, 7.0), (20.0, 7.0)]);
                self.line(&[(4.0, 12.0), (20.0, 12.0)]);
                self.line(&[(4.0, 17.0), (14.0, 17.0)]);
            }
            Icon::Sidebar => {
                self.rrect(3.5, 5.0, 17.0, 14.0, 2.5);
                self.line(&[(9.0, 5.0), (9.0, 19.0)]);
            }
            Icon::PanelRight => {
                self.rrect(3.5, 5.0, 17.0, 14.0, 2.5);
                self.line(&[(15.0, 5.0), (15.0, 19.0)]);
            }
            Icon::Back => self.line(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]),
            Icon::Forward | Icon::ChevronRight => {
                self.line(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]);
            }
            Icon::ChevronDown => self.line(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]),
            Icon::Chat => {
                let a0 = (4.1f32).atan2(-6.9);
                let a1 = (7.1f32).atan2(-3.7) + TAU;
                let mut pts = arc(12.0, 11.5, 8.0, a0, a1, 28);
                pts.push((4.0, 19.5));
                self.path(pts, true);
            }
            Icon::Code => {
                self.line(&[(8.0, 8.0), (4.0, 12.0), (8.0, 16.0)]);
                self.line(&[(16.0, 8.0), (20.0, 12.0), (16.0, 16.0)]);
                self.line(&[(13.5, 5.5), (10.5, 18.5)]);
            }
            Icon::FileCode => {
                self.line(&[(8.0, 8.0), (4.0, 12.0), (8.0, 16.0)]);
                self.line(&[(16.0, 8.0), (20.0, 12.0), (16.0, 16.0)]);
            }
            Icon::Plug => {
                self.line(&[(9.0, 2.5), (9.0, 7.5)]);
                self.line(&[(15.0, 2.5), (15.0, 7.5)]);
                let mut body = vec![(6.0, 7.5), (18.0, 7.5)];
                body.extend(arc(12.0, 11.5, 6.0, 0.0, PI, 16));
                self.path(body, true);
                self.line(&[(12.0, 17.5), (12.0, 21.5)]);
            }
            Icon::Globe => {
                self.circle(12.0, 12.0, 8.5);
                self.line(&[(3.5, 12.0), (20.5, 12.0)]);
                let round = arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI, 32).into_iter();
                let round = round.map(|(x, y)| (12.0 + x * 3.6, 12.0 + y * 8.5));
                self.path(round.collect(), true);
            }
            Icon::Plus => {
                self.line(&[(12.0, 5.0), (12.0, 19.0)]);
                self.line(&[(5.0, 12.0), (19.0, 12.0)]);
            }
            Icon::Minus => self.line(&[(5.0, 12.0), (19.0, 12.0)]),
            Icon::Bolt => {
                let bolt = [
                    (13.2, 3.2),
                    (5.0, 13.6),
                    (11.2, 13.6),
                    (10.6, 20.8),
                    (19.0, 10.2),
                    (12.6, 10.2),
                ];
                self.path(bolt.to_vec(), true);
            }
            Icon::Play => {
                self.path(vec![(7.5, 4.8), (19.0, 12.0), (7.5, 19.2)], true);
            }
            Icon::Fit => {
                for (x, y) in [(4.5, 4.5), (19.5, 4.5), (4.5, 19.5), (19.5, 19.5)] {
                    let inside = |at: f32| if at < 12.0 { at + 5.0 } else { at - 5.0 };
                    self.line(&[(inside(x), y), (x, y), (x, inside(y))]);
                }
                self.rrect(9.0, 9.0, 6.0, 6.0, 1.0);
            }
            Icon::Grow | Icon::Shrink => {
                for side in [1.0, -1.0] {
                    let at = |x: f32, y: f32| (12.0 + x * side, 12.0 - y * side);
                    let (tip, back) = if icon == Icon::Grow {
                        (7.5, 1.5)
                    } else {
                        (2.0, 8.0)
                    };
                    let hook = if icon == Icon::Grow {
                        tip - 5.5
                    } else {
                        tip + 5.5
                    };
                    self.line(&[at(back, back), at(tip, tip)]);
                    self.line(&[at(hook, tip), at(tip, tip), at(tip, hook)]);
                }
            }
            Icon::Palette => {
                self.circle(12.0, 12.0, 8.5);
                self.dot(8.5, 10.0, 1.3);
                self.dot(12.0, 7.6, 1.3);
                self.dot(15.6, 10.0, 1.3);
                self.dot(10.5, 15.2, 1.6);
            }
            Icon::Key => {
                self.circle(8.0, 16.0, 3.8);
                self.line(&[(10.7, 13.3), (19.5, 4.5)]);
                self.line(&[(16.2, 7.8), (18.6, 10.2)]);
                self.line(&[(13.9, 10.1), (15.6, 11.8)]);
            }
            Icon::Keyboard => {
                self.rrect(3.0, 6.0, 18.0, 12.0, 2.5);
                for x in [7.0, 10.3, 13.7, 17.0] {
                    self.dot(x, 10.2, 0.95);
                }
                self.line(&[(8.0, 14.4), (16.0, 14.4)]);
            }
            Icon::Info => {
                self.circle(12.0, 12.0, 8.8);
                self.line(&[(12.0, 11.0), (12.0, 16.4)]);
                self.dot(12.0, 7.9, 1.15);
            }
            Icon::Eye | Icon::EyeOff => {
                let n = 16;
                let mut pts: Vec<(f32, f32)> = (0..=n)
                    .map(|i| {
                        let a = PI * i as f32 / n as f32;
                        (12.0 - 9.5 * a.cos(), 12.0 - 6.2 * a.sin())
                    })
                    .collect();
                pts.extend((1..n).map(|i| {
                    let a = PI * i as f32 / n as f32;
                    (12.0 + 9.5 * a.cos(), 12.0 + 6.2 * a.sin())
                }));
                self.path(pts, true);
                self.circle(12.0, 12.0, 2.8);
                if icon == Icon::EyeOff {
                    self.line(&[(4.0, 4.5), (20.0, 19.5)]);
                }
            }
            Icon::File => {
                let corner = [(13.5, 3.5), (18.5, 8.5)];
                self.path(
                    vec![(5.5, 3.5), corner[0], corner[1], (18.5, 20.5), (5.5, 20.5)],
                    true,
                );
                self.line(&[corner[0], (13.5, 8.5), corner[1]]);
            }
            Icon::Image => {
                self.rrect(3.5, 5.0, 17.0, 14.0, 2.5);
                self.circle(8.6, 9.8, 1.5);
                self.line(&[
                    (4.5, 17.5),
                    (10.0, 13.0),
                    (13.0, 15.5),
                    (16.2, 12.5),
                    (20.0, 16.5),
                ]);
            }
            Icon::Pencil => {
                self.path(
                    vec![
                        (4.5, 19.5),
                        (5.5, 15.2),
                        (15.8, 4.9),
                        (19.1, 8.2),
                        (8.8, 18.5),
                    ],
                    true,
                );
                self.line(&[(13.4, 7.3), (16.7, 10.6)]);
            }
            Icon::Shield => {
                let half = [(18.8, 6.2), (18.8, 11.5), (17.4, 15.4), (14.9, 18.5)];
                let mut pts = vec![(12.0, 3.6)];
                pts.extend(half);
                pts.push((12.0, 20.4));
                pts.extend(half.iter().rev().map(|&(x, y)| (24.0 - x, y)));
                self.path(pts, true);
            }
            Icon::Pin => {
                self.line(&[(8.0, 4.0), (16.0, 4.0)]);
                self.path(
                    vec![
                        (9.2, 4.0),
                        (9.2, 10.0),
                        (6.5, 14.5),
                        (17.5, 14.5),
                        (14.8, 10.0),
                        (14.8, 4.0),
                    ],
                    false,
                );
                self.line(&[(12.0, 14.5), (12.0, 20.5)]);
            }
            Icon::Trash => {
                self.line(&[(4.5, 6.8), (19.5, 6.8)]);
                self.line(&[(9.0, 6.8), (9.6, 4.0), (14.4, 4.0), (15.0, 6.8)]);
                self.line(&[(6.3, 6.8), (7.3, 20.0), (16.7, 20.0), (17.7, 6.8)]);
                self.line(&[(10.2, 10.8), (10.5, 16.2)]);
                self.line(&[(13.8, 10.8), (13.5, 16.2)]);
            }
            Icon::Thought | Icon::ThoughtLit => {
                let mut bulb = arc(12.0, 9.6, 6.2, 0.72 * PI, 2.28 * PI, 16);
                bulb.push((14.8, 17.0));
                bulb.push((9.2, 17.0));
                if icon == Icon::ThoughtLit {
                    let glass = bulb.iter().map(|&(x, y)| self.p(x, y)).collect();
                    let light = self.color.gamma_multiply(0.45);
                    let light = Shape::convex_polygon(glass, light, Stroke::NONE);
                    self.painter.add(light);
                }
                self.path(bulb, true);
                self.line(&[(10.0, 20.4), (14.0, 20.4)]);
            }
            Icon::Usage => {
                self.line(&[(5.0, 19.0), (5.0, 13.0)]);
                self.line(&[(12.0, 19.0), (12.0, 5.0)]);
                self.line(&[(19.0, 19.0), (19.0, 9.0)]);
            }
            Icon::At => {
                self.circle(12.0, 12.0, 3.4);
                let mut tail = vec![(15.4, 8.6)];
                tail.extend(arc(17.95, 12.9, 2.55, PI, 0.0, 10));
                tail.extend(arc(12.0, 12.0, 8.5, 0.0, -5.35, 36));
                self.path(tail, false);
            }
            Icon::Skill => {
                self.rrect(4.0, 4.0, 16.0, 16.0, 4.0);
                self.line(&[(10.0, 16.2), (14.0, 7.8)]);
            }
            Icon::Search => {
                self.circle(11.0, 11.0, 6.5);
                self.line(&[(20.0, 20.0), (15.8, 15.8)]);
            }
            Icon::Folder => {
                let mut pts = arc(5.5, 7.5, 2.0, PI, PI + FRAC_PI_2, 4);
                pts.extend([(9.5, 5.5), (11.5, 7.5)]);
                pts.extend(arc(18.5, 9.5, 2.0, -FRAC_PI_2, 0.0, 4));
                pts.extend(arc(18.5, 17.0, 2.0, 0.0, FRAC_PI_2, 4));
                pts.extend(arc(5.5, 17.0, 2.0, FRAC_PI_2, PI, 4));
                self.path(pts, true);
            }
            Icon::List => {
                for y in [7.0, 12.0, 17.0] {
                    self.dot(5.0, y, 1.3);
                    self.line(&[(9.0, y), (20.0, y)]);
                }
            }
            Icon::Dots => {
                self.dot(5.0, 12.0, 1.6);
                self.dot(12.0, 12.0, 1.6);
                self.dot(19.0, 12.0, 1.6);
            }
            Icon::Settings => {
                let mut pts = Vec::new();
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    for (da, r) in [(-0.3, 7.0), (-0.17, 9.6), (0.17, 9.6), (0.3, 7.0)] {
                        pts.push((12.0 + (a + da).cos() * r, 12.0 + (a + da).sin() * r));
                    }
                }
                self.path(pts, true);
                self.circle(12.0, 12.0, 3.0);
            }
            Icon::Branch => {
                self.circle(6.0, 5.0, 2.0);
                self.circle(6.0, 19.0, 2.0);
                self.circle(18.0, 7.0, 2.0);
                self.line(&[(6.0, 7.0), (6.0, 17.0)]);
                let mut pts = arc(12.0, 9.0, 6.0, 0.0, FRAC_PI_2, 8);
                pts.push((8.0, 15.0));
                self.path(pts, false);
            }
            Icon::Diff => {
                self.line(&[(12.0, 4.0), (12.0, 12.0)]);
                self.line(&[(8.0, 8.0), (16.0, 8.0)]);
                self.line(&[(8.0, 18.0), (16.0, 18.0)]);
            }
            Icon::Terminal => {
                self.rrect(3.5, 5.0, 17.0, 14.0, 2.5);
                self.line(&[(7.5, 10.0), (10.0, 12.0), (7.5, 14.0)]);
                self.line(&[(12.5, 14.0), (16.5, 14.0)]);
            }
            Icon::Copy => {
                self.rrect(8.0, 8.0, 12.0, 12.0, 2.0);
                let mut pts = vec![(16.0, 8.0)];
                pts.extend(arc(14.0, 6.0, 2.0, 0.0, -FRAC_PI_2, 4));
                pts.extend(arc(6.0, 6.0, 2.0, -FRAC_PI_2, -PI, 4));
                pts.extend(arc(6.0, 14.0, 2.0, PI, FRAC_PI_2, 4));
                pts.push((8.0, 16.0));
                self.path(pts, false);
            }
            Icon::Save => {
                self.line(&[(12.0, 4.0), (12.0, 15.0)]);
                self.line(&[(7.5, 10.5), (12.0, 15.0), (16.5, 10.5)]);
                self.line(&[(4.5, 15.5), (4.5, 19.5), (19.5, 19.5), (19.5, 15.5)]);
            }
            Icon::Retry => {
                self.path(arc(12.0, 11.0, 8.0, 0.0, -TAU + PI / 4.0, 30), false);
                self.line(&[(20.0, 5.0), (20.0, 11.0), (14.0, 11.0)]);
            }
            Icon::Screen => {
                self.rrect(3.0, 4.5, 18.0, 12.0, 2.0);
                self.line(&[(8.5, 20.0), (15.5, 20.0)]);
                self.line(&[(12.0, 16.5), (12.0, 20.0)]);
            }
            Icon::Tablet => {
                self.rrect(5.0, 3.0, 14.0, 18.0, 2.0);
                self.dot(12.0, 18.0, 1.0);
            }
            Icon::Phone => {
                self.rrect(7.5, 3.0, 9.0, 18.0, 2.0);
                self.dot(12.0, 18.0, 1.0);
            }
            Icon::Around => {
                self.rrect(3.5, 3.5, 17.0, 17.0, 2.5);
                self.rrect(8.5, 8.5, 7.0, 7.0, 1.0);
            }
            Icon::ArrowDown => {
                self.line(&[(12.0, 5.0), (12.0, 19.0)]);
                self.line(&[(6.0, 13.0), (12.0, 19.0), (18.0, 13.0)]);
            }
            Icon::Bold => {
                self.line(&[(7.5, 5.0), (7.5, 19.0)]);
                let mut top = vec![(7.5, 5.0), (12.5, 5.0)];
                top.extend(arc(12.5, 8.4, 3.4, -PI / 2.0, PI / 2.0, 12));
                top.push((7.5, 11.8));
                self.path(top, false);
                let mut low = vec![(7.5, 11.8), (13.0, 11.8)];
                low.extend(arc(13.0, 15.4, 3.6, -PI / 2.0, PI / 2.0, 12));
                low.push((7.5, 19.0));
                self.path(low, false);
            }
            Icon::AlignLeft | Icon::AlignCenter | Icon::AlignRight => {
                let short = match icon {
                    Icon::AlignLeft => (4.0, 13.0),
                    Icon::AlignCenter => (7.5, 16.5),
                    _ => (11.0, 20.0),
                };
                for (y, (from, to)) in [
                    (5.5, (4.0, 20.0)),
                    (10.0, short),
                    (14.5, (4.0, 20.0)),
                    (19.0, short),
                ] {
                    self.line(&[(from, y), (to, y)]);
                }
            }
            Icon::Outside => {
                let frame = vec![
                    (11.0, 6.0),
                    (5.0, 6.0),
                    (5.0, 19.0),
                    (18.0, 19.0),
                    (18.0, 13.0),
                ];
                self.path(frame, false);
                self.line(&[(14.5, 4.0), (20.0, 4.0), (20.0, 9.5)]);
                self.line(&[(20.0, 4.0), (11.5, 12.5)]);
            }
            Icon::Undo => {
                let mut bend = vec![(4.5, 9.0)];
                bend.extend(arc(14.5, 14.0, 5.0, -PI / 2.0, PI / 2.0, 20));
                bend.push((9.0, 19.0));
                self.path(bend, false);
                self.line(&[(9.0, 4.5), (4.5, 9.0), (9.0, 13.5)]);
            }
            Icon::Check => self.line(&[(5.0, 12.0), (10.0, 17.0), (19.0, 7.0)]),
            Icon::ArrowUp => {
                self.line(&[(12.0, 19.0), (12.0, 5.0)]);
                self.line(&[(5.0, 12.0), (12.0, 5.0), (19.0, 12.0)]);
            }
            Icon::Stop => {
                let r = Rect::from_min_max(self.p(7.0, 7.0), self.p(17.0, 17.0));
                self.painter
                    .rect_filled(r, (2.0 * self.scale) as u8, self.color);
            }
            Icon::Close => {
                self.line(&[(6.0, 6.0), (18.0, 18.0)]);
                self.line(&[(18.0, 6.0), (6.0, 18.0)]);
            }
        }
    }
}
