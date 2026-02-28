use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Style, Stylize},
    symbols::merge::MergeStrategy,
    widgets::{Block, Clear, Padding, Paragraph},
};
use terminal_games_sdk::terminput::Event;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug)]
pub struct Pipe {
    endpoint0: Point,
    endpoint1: Point,
    path: Vec<Point>,
}

#[derive(Debug)]
pub struct Game {
    pub selected: Option<usize>,
    pub width: i32,
    pub height: i32,
    pub cursor: Point,
    pub old_cursor: Point,
    pub pipes: Vec<Pipe>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            selected: Some(0),
            width: 6,
            height: 6,
            old_cursor: Point { x: 2, y: 2 },
            cursor: Point { x: 2, y: 2 },
            pipes: vec![Pipe {
                endpoint0: Point { x: 2, y: 2 },
                endpoint1: Point { x: 4, y: 4 },
                path: vec![Point { x: 2, y: 2 }],
            }],
        }
    }

    pub fn update(&mut self, event: Event) {
        match event {
            Event::FocusGained => (),
            Event::FocusLost => (),
            Event::Key(key) => match key.code {
                terminal_games_sdk::terminput::KeyCode::Left => self.cursor.x -= 1,
                terminal_games_sdk::terminput::KeyCode::Right => self.cursor.x += 1,
                terminal_games_sdk::terminput::KeyCode::Up => self.cursor.y -= 1,
                terminal_games_sdk::terminput::KeyCode::Down => self.cursor.y += 1,
                terminal_games_sdk::terminput::KeyCode::Char(c) => match c.to_ascii_lowercase() {
                    'h' => self.cursor.x -= 1,
                    'l' => self.cursor.x += 1,
                    'j' => self.cursor.y += 1,
                    'k' => self.cursor.y -= 1,
                    _ => (),
                },
                _ => (),
            },
            Event::Mouse(_) => (),
            Event::Paste(_) => (),
            Event::Resize { rows: _, cols: _ } => (),
        }

        self.cursor.x = self.cursor.x.clamp(0, self.width - 1);
        self.cursor.y = self.cursor.y.clamp(0, self.height - 1);

        if self.cursor != self.old_cursor
            && let Some(selected) = self.selected
        {
            if let Some(i) = self.pipes[selected]
                .path
                .iter()
                .copied()
                .position(|x| x == self.cursor)
            {
                self.pipes[selected].path.truncate(i + 1);
            } else {
                self.pipes[selected].path.push(self.cursor);
            }
        }
        self.old_cursor = self.cursor;
    }

    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let col_constraints = (0..self.width).map(|_| Constraint::Length(14));
        let row_constraints = (0..self.height).map(|_| Constraint::Length(7));
        let horizontal = Layout::horizontal(col_constraints).spacing(Spacing::Overlap(1));
        let vertical = Layout::vertical(row_constraints).spacing(Spacing::Overlap(1));
        let rows = vertical.split(area);
        let cells = rows.iter().flat_map(|&row| horizontal.split(row).to_vec());

        for (i, rect) in cells.enumerate() {
            let cell = self.cursor.y * self.height + self.cursor.x;
            let selected = (i as i32) == cell;
            let block = Block::bordered()
                .border_style(Style::new().dim())
                .padding(Padding::horizontal(1))
                .merge_borders(MergeStrategy::Exact);
            frame.render_widget(&block, rect);
            if selected {
                frame.render_widget(Block::new().bg(Color::DarkGray), block.inner(rect));
            }
        }
        let mut draw = |i: i32, rect: Rect, endpoint: bool| {
            let color = Color::Blue;
            frame.render_widget(Clear, rect);
            match endpoint {
                true => frame.render_widget(
                    Paragraph::new(format!("\n  01")).bg(color).fg(Color::Black),
                    rect,
                ),
                false => frame.render_widget(Block::new().bg(color), rect),
            }
        };

        for (i, pipe) in self.pipes.iter().enumerate() {
            for window in pipe.path.windows(2) {
                let [a, b] = window else {
                    panic!("size of 2");
                };
                let (dx, dy, w, h) = match (b.x - a.x, b.y - a.y) {
                    (1, 0) => (6, 3, 14, 1),
                    (0, 1) => (6, 3, 2, 7),
                    (-1, 0) => (-6, 3, 14, 1),
                    (0, -1) => (6, -3, 2, 7),
                    _ => (0, 0, 0, 0),
                };
                draw(
                    i as i32,
                    Rect {
                        x: (13 * a.x + dx) as u16,
                        y: (6 * a.y + dy) as u16,
                        width: w,
                        height: h,
                    },
                    false,
                );
            }
            for endpoint in [&pipe.endpoint0, &pipe.endpoint1] {
                draw(
                    i as i32,
                    Rect {
                        x: 13 * (endpoint.x as u16) + 4,
                        y: 6 * (endpoint.y as u16) + 2,
                        width: 6,
                        height: 3,
                    },
                    true,
                )
            }
        }

        frame.render_widget(
            Paragraph::new(format!("{:?}", self)).wrap(ratatui::widgets::Wrap { trim: false }),
            Rect {
                x: 0,
                y: 40,
                width: 80,
                height: 40,
            },
        );
        // for x in 0..self.width as u16 {
        //     for y in 0..self.height as u16 {
        //         if x as i32 <= self.cursor.x - 1 {
        //             draw(
        //                 0,
        //                 Rect {
        //                     x: 13 * x + 4,
        //                     y: 6 * y + 3,
        //                     width: 10,
        //                     height: 1,
        //                 },
        //                 false,
        //             );
        //         }
        //         if x as i32 <= self.cursor.x && x > 0 {
        //             draw(
        //                 0,
        //                 Rect {
        //                     x: 13 * x,
        //                     y: 6 * y + 3,
        //                     width: 10,
        //                     height: 1,
        //                 },
        //                 false,
        //             );
        //         }
        //         if x == 0 {
        //             draw(
        //                 0,
        //                 Rect {
        //                     x: 13 * x + 4,
        //                     y: 6 * y + 2,
        //                     width: 6,
        //                     height: 3,
        //                 },
        //                 true,
        //             );
        //         }
        //     }
        // }
    }
}
