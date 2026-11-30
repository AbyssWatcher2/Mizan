use iced::widget::canvas::{self, path::Arc, Frame, Geometry, Path, Program, Stroke};
use iced::{mouse, Color, Point, Radians, Rectangle, Size, Theme};
use mizan_core::Cell;
use std::f32::consts::TAU;

use crate::Message;

pub struct Chart {
    pub kind: String,
    pub cells: Vec<Cell>,
}

const PALETTE: [Color; 5] = [
    Color::from_rgb(0.22, 0.49, 0.41),
    Color::from_rgb(0.76, 0.46, 0.28),
    Color::from_rgb(0.36, 0.54, 0.73),
    Color::from_rgb(0.65, 0.41, 0.62),
    Color::from_rgb(0.49, 0.58, 0.35),
];

impl Program<Message> for Chart {
    type State = ();

    fn update(
        &self,
        _: &mut (),
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return (canvas::event::Status::Ignored, None);
        };
        let Some(position) = cursor.position_in(bounds) else {
            return (canvas::event::Status::Ignored, None);
        };
        let picked = match self.kind.as_str() {
            "donut" => {
                let center = Point::new(bounds.width / 2., bounds.height / 2.);
                let offset = position - center;
                let radius = bounds.height.min(bounds.width) / 2. - 22.;
                if (offset.x * offset.x + offset.y * offset.y).sqrt() < radius - 14.
                    || (offset.x * offset.x + offset.y * offset.y).sqrt() > radius + 14.
                {
                    None
                } else {
                    let angle = offset.y.atan2(offset.x).rem_euclid(TAU);
                    self.arc_ranges()
                        .into_iter()
                        .position(|(start, end)| angle >= start && angle < end)
                }
            }
            "stacked bar" => {
                let groups = self.stacks();
                let band = bounds.width / groups.len().max(1) as f32;
                let row = (position.x / band) as usize;
                groups.get(row).and_then(|indices| indices.first().copied())
            }
            _ => {
                let band = bounds.width / self.cells.len().max(1) as f32;
                Some((position.x / band) as usize)
            }
        };
        let message = picked
            .and_then(|i| self.cells.get(i))
            .map(|cell| Message::Drill(cell.ids.clone()));
        (canvas::event::Status::Captured, message)
    }

    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if self.cells.is_empty() {
            return vec![frame.into_geometry()];
        }
        let mid = bounds.height / 2.;
        let size = bounds.width;
        let max = self
            .cells
            .iter()
            .map(|c| c.amount.unsigned_abs())
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        if self.kind == "donut" {
            let radius = bounds.height.min(size) / 2. - 22.;
            for (i, (start, end)) in self
                .arc_ranges()
                .into_iter()
                .enumerate()
                .filter(|(_, range)| range.1 > range.0)
            {
                let arc = Path::new(|b| {
                    b.arc(Arc {
                        center: Point::new(size / 2., mid),
                        radius,
                        start_angle: Radians(start),
                        end_angle: Radians(end),
                    })
                });
                frame.stroke(
                    &arc,
                    Stroke::default()
                        .with_color(PALETTE[i % PALETTE.len()])
                        .with_width(24.),
                );
            }
        } else {
            frame.stroke(
                &Path::line(Point::new(0., mid), Point::new(size, mid)),
                Stroke::default().with_color(Color::from_rgb(0.57, 0.63, 0.60)),
            );
            let band = size / self.cells.len() as f32;
            match self.kind.as_str() {
                "line" => {
                    let points: Vec<_> = self
                        .cells
                        .iter()
                        .enumerate()
                        .map(|(i, c)| {
                            Point::new(
                                band * (i as f32 + 0.5),
                                mid - c.amount as f32 / max * (mid - 12.),
                            )
                        })
                        .collect();
                    let line = Path::new(|path| {
                        path.move_to(points[0]);
                        for point in &points[1..] {
                            path.line_to(*point);
                        }
                    });
                    frame.stroke(
                        &line,
                        Stroke::default().with_color(PALETTE[0]).with_width(2.5),
                    );
                    for point in points {
                        frame.fill(&Path::circle(point, 3.5), PALETTE[0]);
                    }
                }
                "stacked bar" => {
                    let groups = self.stacks();
                    let band = size / groups.len().max(1) as f32;
                    let max = groups
                        .iter()
                        .map(|indices| {
                            indices
                                .iter()
                                .map(|i| self.cells[*i].amount.unsigned_abs())
                                .sum::<u64>()
                        })
                        .max()
                        .unwrap_or(1)
                        .max(1) as f32;
                    for (i, indices) in groups.iter().enumerate() {
                        let mut up = mid;
                        let mut down = mid;
                        for (segment, index) in indices.iter().enumerate() {
                            let amount = self.cells[*index].amount;
                            let height = amount.unsigned_abs() as f32 / max * (mid - 12.);
                            let y = if amount < 0 {
                                let y = down;
                                down += height;
                                y
                            } else {
                                up -= height;
                                up
                            };
                            frame.fill_rectangle(
                                Point::new(band * (i as f32 + 0.18), y),
                                Size::new(band * 0.64, height),
                                PALETTE[segment % PALETTE.len()],
                            );
                        }
                    }
                }
                _ => {
                    for (i, c) in self.cells.iter().enumerate() {
                        let y = c.amount as f32 / max * (mid - 12.);
                        frame.fill_rectangle(
                            Point::new(band * (i as f32 + 0.19), mid - y.max(0.)),
                            Size::new(band * 0.62, y.abs()),
                            PALETTE[usize::from(y < 0.)],
                        );
                    }
                }
            }
        }
        vec![frame.into_geometry()]
    }
}
impl Chart {
    fn arc_ranges(&self) -> Vec<(f32, f32)> {
        let total = self
            .cells
            .iter()
            .map(|c| c.amount.unsigned_abs())
            .sum::<u64>()
            .max(1) as f32;
        let mut begin = 0.;
        self.cells
            .iter()
            .map(|c| {
                let start = begin;
                begin += c.amount.unsigned_abs() as f32 / total * TAU;
                (start, begin)
            })
            .collect()
    }
    fn stacks(&self) -> Vec<Vec<usize>> {
        let mut groups: std::collections::BTreeMap<&str, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (i, cell) in self.cells.iter().enumerate() {
            groups.entry(&cell.row).or_default().push(i);
        }
        groups.into_values().collect()
    }
}
