use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Style, Stylize},
    symbols::merge::MergeStrategy,
    widgets::{Block, Clear, Padding, Paragraph},
};
use terminal_games_sdk::terminput::{Event, KeyCode};

use crate::generate::{self, generate};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone)]
pub struct Pipe {
    endpoint0: Point,
    endpoint1: Point,
    path: Vec<Point>,
}

#[derive(Debug)]
pub struct Game {
    pub selected: Option<usize>,
    just_finished: bool,
    pub width: i32,
    pub height: i32,
    pub cursor: Point,
    pub old_cursor: Point,
    pub pipes: Vec<Pipe>,
    pub backup_pipes: Vec<Pipe>,
}

#[derive(Debug)]
enum WhatIsHere {
    Endpoint { i: usize },
    Path { i: usize, j: usize },
    Nothing,
}

impl Game {
    pub fn new() -> Self {
        Self {
            selected: None,
            just_finished: false,
            width: 6,
            height: 6,
            old_cursor: Point { x: 0, y: 0 },
            cursor: Point { x: 0, y: 0 },
            // pipes: vec![
            //     Pipe {
            //         endpoint0: Point { x: 2, y: 2 },
            //         endpoint1: Point { x: 4, y: 4 },
            //         path: vec![],
            //     },
            //     Pipe {
            //         endpoint0: Point { x: 1, y: 4 },
            //         endpoint1: Point { x: 3, y: 3 },
            //         path: vec![],
            //     },
            //     Pipe {
            //         endpoint0: Point { x: 3, y: 5 },
            //         endpoint1: Point { x: 5, y: 4 },
            //         path: vec![],
            //     },
            //     Pipe {
            //         endpoint0: Point { x: 1, y: 2 },
            //         endpoint1: Point { x: 5, y: 3 },
            //         path: vec![],
            //     },
            //     Pipe {
            //         endpoint0: Point { x: 5, y: 0 },
            //         endpoint1: Point { x: 3, y: 4 },
            //         path: vec![],
            //     },
            // ],
            pipes: generate(6, 6)
                .iter()
                .map(|((x1, y1), (x2, y2))| Pipe {
                    endpoint0: Point {
                        x: *x1 as i32,
                        y: *y1 as i32,
                    },
                    endpoint1: Point {
                        x: *x2 as i32,
                        y: *y2 as i32,
                    },
                    path: vec![],
                })
                .collect(),
            backup_pipes: vec![],
        }
    }

    fn whatishere(&self, point: Point) -> WhatIsHere {
        for (i, pipe) in self.pipes.iter().enumerate() {
            if pipe.endpoint0 == point || pipe.endpoint1 == point {
                return WhatIsHere::Endpoint { i };
            }
            if let Some(j) = pipe.path.iter().copied().position(|x| x == point) {
                return WhatIsHere::Path { i, j };
            }
        }
        WhatIsHere::Nothing
    }

    fn truncate_others(&mut self, selected: usize) {
        let curr_pipe = self.pipes[selected].clone();
        for (i, pipe) in self.pipes.iter_mut().enumerate() {
            if i == selected {
                continue;
            }
            pipe.path = self.backup_pipes[i]
                .path
                .iter()
                .copied()
                .take_while(|x| !curr_pipe.path.contains(x))
                .collect()
        }
    }

    pub fn update(&mut self, event: Event, dt: Duration) {
        match event {
            Event::FocusGained => (),
            Event::FocusLost => (),
            Event::Key(key) => match key.code {
                KeyCode::Left => self.cursor.x -= 1,
                KeyCode::Right => self.cursor.x += 1,
                KeyCode::Up => self.cursor.y -= 1,
                KeyCode::Down => self.cursor.y += 1,
                KeyCode::Char(c) => match c.to_ascii_lowercase() {
                    'h' | 'a' => self.cursor.x -= 1,
                    'l' | 'd' => self.cursor.x += 1,
                    'j' | 's' => self.cursor.y += 1,
                    'k' | 'w' => self.cursor.y -= 1,
                    ' ' if !self.just_finished => {
                        if self.selected.is_some() {
                            self.selected = None;
                        } else {
                            match self.whatishere(self.cursor) {
                                WhatIsHere::Endpoint { i } => {
                                    self.selected = Some(i);
                                    self.pipes[i].path = vec![self.cursor];
                                    self.backup_pipes = self.pipes.clone();
                                }
                                WhatIsHere::Path { i, j } => {
                                    self.selected = Some(i);
                                    self.pipes[i].path.truncate(j + 1);
                                    self.backup_pipes = self.pipes.clone();
                                }
                                WhatIsHere::Nothing => {}
                            }
                        }
                        return;
                    }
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

        let whatishere = self.whatishere(self.cursor);

        if self.cursor != self.old_cursor {
            self.just_finished = false;
        }
        if self.cursor != self.old_cursor
            && let Some(selected) = self.selected
        {
            if let WhatIsHere::Endpoint { i } = whatishere
                && self.selected.is_some_and(|selected| selected != i)
            {
                self.cursor = self.old_cursor;
                return;
            }

            if let Some(i) = self.pipes[selected]
                .path
                .iter()
                .copied()
                .position(|x| x == self.cursor)
            {
                self.pipes[selected].path.truncate(i + 1);
            } else {
                self.pipes[selected].path.push(self.cursor);
                if self.cursor != self.pipes[selected].path[0]
                    && (self.cursor == self.pipes[selected].endpoint0
                        || self.cursor == self.pipes[selected].endpoint1)
                {
                    self.selected = None;
                    self.just_finished = true;
                }
            }
            self.truncate_others(selected);
        }
        self.old_cursor = self.cursor;
    }

    pub fn check_win(&self) -> bool {
        let is_full = self.pipes.iter().map(|x| x.path.len()).sum::<usize>()
            == (self.width * self.height) as usize;
        let is_connected = self.pipes.iter().all(|pipe| {
            pipe.path
                .iter()
                .filter(|x| **x == pipe.endpoint0 || **x == pipe.endpoint1)
                .count()
                == 2
        });
        is_full && is_connected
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
                frame.render_widget(
                    Block::new().bg(if self.selected.is_some() {
                        Color::DarkGray
                    } else {
                        Color::Black
                    }),
                    block.inner(rect),
                );
            }
        }
        let mut draw = |i: i32, rect: Rect, endpoint: bool| {
            let color = match i {
                0 => Color::Red,
                1 => Color::Green,
                2 => Color::Blue,
                3 => Color::Yellow,
                4 => Color::Cyan,
                _ => Color::White,
            };
            frame.render_widget(Clear, rect);
            match endpoint {
                true => frame.render_widget(
                    Paragraph::new(format!("\n  {:02}", i))
                        .bg(color)
                        .fg(Color::Black),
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

        frame.render_widget(Paragraph::new(format!("{:?}", self.check_win())), area);
    }
}
