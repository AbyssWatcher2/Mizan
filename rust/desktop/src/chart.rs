use iced::widget::canvas::{self, Frame, Geometry, Path, Program, Stroke};
use iced::{mouse, Color, Point, Rectangle, Size, Theme};
use mizan_core::{Cell, ReportPoint};
use std::f32::consts::TAU;

use crate::Message;

pub struct Chart {
    pub kind: String,
    pub cells: Vec<Cell>,
    pub source: Option<(String, String, String)>,
    pub selected: Option<ReportPoint>,
    pub title: String,
    pub colors: Vec<Color>,
    pub labels: Vec<String>,
}

const PALETTE: [Color; 5] = [
    Color::from_rgb(0.22, 0.49, 0.41),
    Color::from_rgb(0.76, 0.46, 0.28),
    Color::from_rgb(0.36, 0.54, 0.73),
    Color::from_rgb(0.65, 0.41, 0.62),
    Color::from_rgb(0.49, 0.58, 0.35),
];

pub fn series_colors(cells: &[Cell], kind: &str) -> Vec<Color> {
    if kind == "stacked bar" {
        let columns = cells
            .iter()
            .map(|cell| cell.column.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let colors: std::collections::BTreeMap<_, _> = columns
            .into_iter()
            .enumerate()
            .map(|(index, key)| (key, PALETTE[index % PALETTE.len()]))
            .collect();
        cells
            .iter()
            .map(|cell| colors[cell.column.as_str()])
            .collect()
    } else {
        (0..cells.len())
            .map(|index| PALETTE[index % PALETTE.len()])
            .collect()
    }
}

pub fn stack_extent(cells: &[Cell]) -> u64 {
    let mut sums = std::collections::BTreeMap::<(&str, bool), u64>::new();
    for cell in cells {
        let total = sums.entry((&cell.row, cell.amount < 0)).or_default();
        *total = total.saturating_add(cell.amount.unsigned_abs());
    }
    sums.into_values().max().unwrap_or(0)
}

impl Chart {
    fn point(&self, cell: &Cell) -> Option<ReportPoint> {
        let (_, group, column_group) = self.source.as_ref()?;
        Some(ReportPoint {
            group: group.clone(),
            row: cell.row.clone(),
            column_group: column_group.clone(),
            column: cell.column.clone(),
        })
    }

    fn is_selected(&self, index: usize) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|selected| self.point(&self.cells[index]).as_ref() == Some(selected))
    }
}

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
            "stacked bar" => self
                .segments(bounds)
                .into_iter()
                .find(|(_, rectangle)| rectangle.contains(position))
                .map(|(index, _)| index),
            _ => {
                let band = bounds.width / self.cells.len().max(1) as f32;
                Some((position.x / band) as usize)
            }
        };
        let message = picked.and_then(|index| {
            let cell = self.cells.get(index)?;
            if let Some((source, _, _)) = &self.source {
                self.point(cell)
                    .map(|point| Message::SelectReportPoint(source.clone(), point))
            } else {
                (!cell.ids.is_empty()).then(|| {
                    Message::ReportDrill(
                        cell.clone(),
                        format!("{} · {}", self.title, self.labels[index]),
                    )
                })
            }
        });
        (canvas::event::Status::Captured, message)
    }

    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        theme: &Theme,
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
                let steps = ((end - start) * radius / 4.).ceil().max(1.) as usize;
                let point = |angle: f32, offset: f32| {
                    Point::new(size / 2. + offset * angle.cos(), mid + offset * angle.sin())
                };
                let arc = Path::new(|path| {
                    let width = if self.is_selected(i) { 16. } else { 12. };
                    path.move_to(point(start, radius + width));
                    for i in 1..=steps {
                        let angle = start + (end - start) * i as f32 / steps as f32;
                        path.line_to(point(angle, radius + width));
                    }
                    for i in (0..=steps).rev() {
                        let angle = start + (end - start) * i as f32 / steps as f32;
                        path.line_to(point(angle, radius - width));
                    }
                    path.close();
                });
                frame.fill(&arc, self.colors[i]);
            }
        } else {
            let grid = crate::design::palette(theme);
            for y in [12., mid, bounds.height - 12.] {
                frame.stroke(
                    &Path::line(Point::new(0., y), Point::new(size, y)),
                    Stroke::default().with_color(grid.border),
                );
            }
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
                    for (index, point) in points.into_iter().enumerate() {
                        frame.fill(
                            &Path::circle(point, if self.is_selected(index) { 6.5 } else { 3.5 }),
                            PALETTE[0],
                        );
                    }
                }
                "stacked bar" => {
                    for (index, rect) in self.segments(bounds) {
                        frame.fill_rectangle(rect.position(), rect.size(), self.colors[index]);
                        if self.is_selected(index) {
                            frame.stroke(
                                &Path::rectangle(rect.position(), rect.size()),
                                Stroke::default()
                                    .with_color(crate::design::palette(theme).ink)
                                    .with_width(2.),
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
                            if self.is_selected(i) {
                                PALETTE[4]
                            } else {
                                PALETTE[usize::from(y < 0.)]
                            },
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
    fn segments(&self, bounds: Rectangle) -> Vec<(usize, Rectangle)> {
        let groups = self.stacks();
        let band = bounds.width / groups.len().max(1) as f32;
        let mid = bounds.height / 2.;
        let max = stack_extent(&self.cells).max(1) as f32;
        let mut rectangles = Vec::new();
        for (i, indices) in groups.iter().enumerate() {
            let mut up = mid;
            let mut down = mid;
            for &index in indices {
                let amount = self.cells[index].amount;
                let height = amount.unsigned_abs() as f32 / max * (mid - 12.);
                let y = if amount < 0 {
                    let y = down;
                    down += height;
                    y
                } else {
                    up -= height;
                    up
                };
                rectangles.push((
                    index,
                    Rectangle {
                        x: band * (i as f32 + 0.18),
                        y,
                        width: band * 0.64,
                        height,
                    },
                ));
            }
        }
        rectangles
    }
}

pub struct Forecast {
    pub points: Vec<mizan_core::ForecastPoint>,
    pub accent: Color,
    pub show_scenario: bool,
}

pub const BASELINE: Color = Color::from_rgb(0.65, 0.69, 0.66);

impl Program<Message> for Forecast {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let low = self
            .points
            .iter()
            .map(|p| p.baseline.min(p.scenario))
            .min()
            .unwrap_or(0);
        let high = self
            .points
            .iter()
            .map(|p| p.baseline.max(p.scenario))
            .max()
            .unwrap_or(0);
        let span = (high - low).max(1) as f32;
        let geometry = |is_delta| {
            Path::new(|path| {
                for (i, p) in self.points.iter().enumerate() {
                    let amount = if is_delta { p.scenario } else { p.baseline };
                    let x = 10.
                        + i as f32 * (bounds.width - 20.) / (self.points.len() - 1).max(1) as f32;
                    let y = bounds.height
                        - 12.
                        - ((amount - low) as f32 / span) * (bounds.height - 24.);
                    if i == 0 {
                        path.move_to(Point::new(x, y));
                    } else {
                        path.line_to(Point::new(x, y));
                    }
                }
            })
        };
        frame.stroke(
            &geometry(false),
            Stroke::default().with_color(BASELINE).with_width(1.5),
        );
        if self.show_scenario {
            frame.stroke(
                &geometry(true),
                Stroke::default().with_color(self.accent).with_width(2.5),
            );
        }
        vec![frame.into_geometry()]
    }
}
