use clap::Parser;
use rand::prelude::*;
use std::collections::{HashMap, HashSet};

/// Steps in a path
#[derive(Clone, Copy, Debug)]
enum Step {
    T,
    L,
    R,
}

#[derive(Clone)]
struct Path {
    steps: Vec<Step>,
}

impl Path {
    fn new(steps: Vec<Step>) -> Self {
        Self { steps }
    }

    /// Generate all coordinates of the path
    fn xys(&self) -> Vec<(i32, i32)> {
        let mut x = 0;
        let mut y = 0;
        let mut dx = 0;
        let mut dy = 1;

        let mut result = vec![(x, y)];

        for step in &self.steps {
            x += dx;
            y += dy;
            result.push((x, y));

            match step {
                Step::L => {
                    let tmp = dx;
                    dx = -dy;
                    dy = tmp;
                }
                Step::R => {
                    let tmp = dx;
                    dx = dy;
                    dy = -tmp;
                }
                Step::T => {
                    x += dx;
                    y += dy;
                    result.push((x, y));
                }
            }
        }
        result
    }

    fn is_non_overlapping(&self) -> bool {
        let pts = self.xys();
        let set: HashSet<_> = pts.iter().collect();
        pts.len() == set.len()
    }
}
struct Mitm {
    list: Vec<Path>,
}

impl Mitm {
    fn new() -> Self {
        Self { list: vec![] }
    }

    /// Simple random walk preparation (simplified vs Python)
    fn prepare(&mut self, budget: usize) {
        let mut rng = thread_rng();

        for _ in 0..2000 {
            let mut steps = vec![];
            for _ in 0..budget {
                let step = match rng.gen_range(0..3) {
                    0 => Step::L,
                    1 => Step::R,
                    _ => Step::T,
                };
                steps.push(step);
            }
            let path = Path::new(steps);
            if path.is_non_overlapping() {
                self.list.push(path);
            }
        }
    }

    fn rand_path(&self) -> Path {
        let mut rng = thread_rng();
        self.list.choose(&mut rng).unwrap().clone()
    }
}

#[derive(Clone)]
struct Grid {
    w: usize,
    h: usize,
    cells: Vec<char>,
}

impl Grid {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            cells: vec![' '; w * h],
        }
    }

    fn clear(&mut self) {
        for c in &mut self.cells {
            *c = ' ';
        }
    }

    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }

    fn get(&self, x: usize, y: usize) -> char {
        self.cells[self.idx(x, y)]
    }

    fn set(&mut self, x: usize, y: usize, c: char) {
        let i = self.idx(x, y);
        self.cells[i] = c;
    }

    fn draw_path(&mut self, path: &Path, ox: i32, oy: i32) -> bool {
        for (x, y) in path.xys() {
            let gx = (ox + x) as usize;
            let gy = (oy + y) as usize;

            if gx >= self.w || gy >= self.h {
                return false;
            }
            if self.get(gx, gy) != ' ' {
                return false;
            }
            self.set(gx, gy, 'x');
        }
        true
    }

    fn print_puzzle(&self) {
        for y in 0..self.h {
            for x in 0..self.w {
                let c = self.get(x, y);
                if c == 'x' {
                    print!("x");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }
}
fn generate(w: usize, h: usize, mitm: &Mitm) -> Grid {
    let mut grid = Grid::new(2 * w + 1, 2 * h + 1);

    loop {
        grid.clear();

        let left = mitm.rand_path();
        if !grid.draw_path(&left, 0, 0) {
            continue;
        }

        let right = mitm.rand_path();
        if !grid.draw_path(&right, (2 * w) as i32, (2 * h) as i32) {
            continue;
        }

        return grid;
    }
}
#[derive(Parser)]
struct Args {
    width: usize,
    height: usize,
    #[arg(short, long, default_value_t = 1)]
    n: usize,
}

fn main() {
    let args = Args::parse();

    if args.width < 4 || args.height < 4 {
        println!("Width and height must be >= 4");
        return;
    }

    let mut mitm = Mitm::new();
    mitm.prepare(12);

    for _ in 0..args.n {
        let grid = generate(args.width, args.height, &mitm);
        println!("{} {}", args.width, args.height);
        grid.print_puzzle();
        println!();
    }
}
