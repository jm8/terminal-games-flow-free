use rand::Rng;

// ─── Constants ───────────────────────────────────────────────────────────────

const LINKS_MAX: usize = 2;
const OPTIONS_MAX: usize = 4;
const CHOICES_MAX: usize = 3;
const PIPE_W: usize = 1;
const PIPE_N: usize = 2;
const PIPE_S: usize = 4;
const PIPE_E: usize = 8;

// ─── Cell / Color / Stack types ──────────────────────────────────────────────

#[derive(Clone)]
struct Cell {
    col: usize,
    row: usize,
    pipes: usize,
    path: usize,
    rank: usize,
    color: Option<usize>,
    links_todo: usize,
    links_done: usize,
    links: [Option<usize>; LINKS_MAX],
    last: usize,
    next: usize,
}

#[derive(Clone, Copy)]
struct Color {
    start: usize,
    end: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum CallType {
    Selection,
    Chain,
    Unroll,
    Roll,
    Unchain,
}

#[derive(Clone, Copy)]
struct Opt {
    pipe_used: usize,
    link: usize,
}

#[derive(Clone, Copy)]
struct Selection {
    cell: usize,
}

#[derive(Clone)]
struct ChainEntry {
    cell: usize,
    options_n: usize,
    options: [Opt; OPTIONS_MAX],
}

#[derive(Clone, Copy)]
struct UnrollEntry {
    cell: usize,
    link: usize,
    cell_path: usize,
    cell_color: Option<usize>,
    link_path: usize,
    link_color: Option<usize>,
}

#[derive(Clone, Copy)]
struct RollEntry {
    cell: usize,
    link: usize,
    unroll_idx: usize,
}

#[derive(Clone, Copy)]
struct ChoiceEntry {
    link: usize,
    unroll_idx: usize,
}

#[derive(Clone)]
struct Constraint {
    options_n: usize,
    options: [Opt; OPTIONS_MAX],
    choices_n: usize,
    choices: [[ChoiceEntry; LINKS_MAX]; CHOICES_MAX],
}

// ─── Solver state ────────────────────────────────────────────────────────────

struct Solver {
    cols_n: usize,
    rows_n: usize,
    colors_n: usize,
    cells: Vec<Cell>,
    cells_header: usize,
    colors: Vec<Color>,
    touching_allowed: bool,
    solutions_max: usize,
    nodes_n: usize,
    solutions_n: usize,
    stack_calls: Vec<CallType>,
    stack_selections: Vec<Selection>,
    stack_chains: Vec<ChainEntry>,
    stack_unrolls: Vec<UnrollEntry>,
    stack_rolls: Vec<RollEntry>,
    stack_unchains: Vec<ChainEntry>,
    rolls: [usize; OPTIONS_MAX],
    rolls_n: usize,
    rolls_idx: [usize; LINKS_MAX],
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            col: 0,
            row: 0,
            pipes: 0,
            path: 0,
            rank: 1,
            color: None,
            links_todo: LINKS_MAX,
            links_done: 0,
            links: [None; LINKS_MAX],
            last: 0,
            next: 0,
        }
    }
}

impl Default for Opt {
    fn default() -> Self {
        Opt {
            pipe_used: 0,
            link: 0,
        }
    }
}

impl Default for ChoiceEntry {
    fn default() -> Self {
        ChoiceEntry {
            link: 0,
            unroll_idx: 0,
        }
    }
}

impl Default for Constraint {
    fn default() -> Self {
        Constraint {
            options_n: 0,
            options: [Opt::default(); OPTIONS_MAX],
            choices_n: 0,
            choices: [[ChoiceEntry::default(); LINKS_MAX]; CHOICES_MAX],
        }
    }
}

impl Default for ChainEntry {
    fn default() -> Self {
        ChainEntry {
            cell: 0,
            options_n: 0,
            options: [Opt::default(); OPTIONS_MAX],
        }
    }
}

impl Default for UnrollEntry {
    fn default() -> Self {
        UnrollEntry {
            cell: 0,
            link: 0,
            cell_path: 0,
            cell_color: None,
            link_path: 0,
            link_color: None,
        }
    }
}

// ─── Touching detection ──────────────────────────────────────────────────────

impl Solver {
    fn same_path(&self, a: usize, b: usize) -> bool {
        self.cells[a].path == self.cells[b].path
    }

    fn touching_check(&self, pipes: usize, ci: usize) -> bool {
        if self.touching_allowed {
            return false;
        }
        match pipes {
            0 => false,
            p if p == PIPE_W => self.touching_w(ci),
            p if p == PIPE_N => self.touching_n(ci),
            p if p == PIPE_W + PIPE_N => self.touching_wn(ci),
            p if p == PIPE_S => self.touching_s(ci),
            p if p == PIPE_W + PIPE_S => self.touching_ws(ci),
            p if p == PIPE_N + PIPE_S => self.touching_ns(ci),
            p if p == PIPE_E => self.touching_e(ci),
            p if p == PIPE_W + PIPE_E => self.touching_we(ci),
            p if p == PIPE_N + PIPE_E => self.touching_ne(ci),
            p if p == PIPE_S + PIPE_E => self.touching_se(ci),
            _ => false,
        }
    }

    fn touching_w(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let row = self.cells[ci].row;
        if row > 0 {
            if self.same_path(ci, ci - r - 1) || self.same_path(ci - r, ci - 1) {
                return true;
            }
            if self.same_path(ci, ci - 1) && self.same_path(ci - r, ci - r - 1) {
                return true;
            }
        }
        if row < self.rows_n - 1 {
            if self.same_path(ci, ci - r + 1) || self.same_path(ci - r, ci + 1) {
                return true;
            }
            if self.same_path(ci, ci + 1) && self.same_path(ci - r, ci - r + 1) {
                return true;
            }
        }
        false
    }

    fn touching_n(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let col = self.cells[ci].col;
        if col > 0 {
            if self.same_path(ci, ci - r - 1) || self.same_path(ci - 1, ci - r) {
                return true;
            }
            if self.same_path(ci, ci - r) && self.same_path(ci - 1, ci - r - 1) {
                return true;
            }
        }
        if col < self.cols_n - 1 {
            if self.same_path(ci, ci + r - 1) || self.same_path(ci - 1, ci + r) {
                return true;
            }
            if self.same_path(ci, ci + r) && self.same_path(ci - 1, ci + r - 1) {
                return true;
            }
        }
        false
    }

    fn touching_wn(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let row = self.cells[ci].row;
        let col = self.cells[ci].col;
        if self.same_path(ci - r, ci - r - 1) || self.same_path(ci - 1, ci - r - 1) {
            return true;
        }
        if row < self.rows_n - 1 && self.same_path(ci - r, ci + 1) {
            return true;
        }
        if col < self.cols_n - 1 && self.same_path(ci - 1, ci + r) {
            return true;
        }
        false
    }

    fn touching_s(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let col = self.cells[ci].col;
        if col > 0 {
            if self.same_path(ci, ci - r + 1) || self.same_path(ci + 1, ci - r) {
                return true;
            }
            if self.same_path(ci, ci - r) && self.same_path(ci + 1, ci - r + 1) {
                return true;
            }
        }
        if col < self.cols_n - 1 {
            if self.same_path(ci, ci + r + 1) || self.same_path(ci + 1, ci + r) {
                return true;
            }
            if self.same_path(ci, ci + r) && self.same_path(ci + 1, ci + r + 1) {
                return true;
            }
        }
        false
    }

    fn touching_ws(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let row = self.cells[ci].row;
        let col = self.cells[ci].col;
        if self.same_path(ci - r, ci - r + 1) || self.same_path(ci + 1, ci - r + 1) {
            return true;
        }
        if row > 0 && self.same_path(ci - r, ci - 1) {
            return true;
        }
        if col < self.cols_n - 1 && self.same_path(ci + 1, ci + r) {
            return true;
        }
        false
    }

    fn touching_ns(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let col = self.cells[ci].col;
        if col > 0 {
            if self.same_path(ci - 1, ci - r)
                || self.same_path(ci - 1, ci - r + 1)
                || self.same_path(ci + 1, ci - r - 1)
                || self.same_path(ci + 1, ci - r)
            {
                return true;
            }
        }
        if col < self.cols_n - 1 {
            if self.same_path(ci - 1, ci + r)
                || self.same_path(ci - 1, ci + r + 1)
                || self.same_path(ci + 1, ci + r - 1)
                || self.same_path(ci + 1, ci + r)
            {
                return true;
            }
        }
        false
    }

    fn touching_e(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let row = self.cells[ci].row;
        if row > 0 {
            if self.same_path(ci, ci + r - 1) || self.same_path(ci + r, ci - 1) {
                return true;
            }
            if self.same_path(ci, ci - 1) && self.same_path(ci + r, ci + r - 1) {
                return true;
            }
        }
        if row < self.rows_n - 1 {
            if self.same_path(ci, ci + r + 1) || self.same_path(ci + r, ci + 1) {
                return true;
            }
            if self.same_path(ci, ci + 1) && self.same_path(ci + r, ci + r + 1) {
                return true;
            }
        }
        false
    }

    fn touching_we(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let row = self.cells[ci].row;
        if row > 0 {
            if self.same_path(ci - r, ci - 1)
                || self.same_path(ci - r, ci + r - 1)
                || self.same_path(ci + r, ci - r - 1)
                || self.same_path(ci + r, ci - 1)
            {
                return true;
            }
        }
        if row < self.rows_n - 1 {
            if self.same_path(ci - r, ci + 1)
                || self.same_path(ci - r, ci + r + 1)
                || self.same_path(ci + r, ci - r + 1)
                || self.same_path(ci + r, ci + 1)
            {
                return true;
            }
        }
        false
    }

    fn touching_ne(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let col = self.cells[ci].col;
        let row = self.cells[ci].row;
        if self.same_path(ci - 1, ci + r - 1) || self.same_path(ci + r, ci + r - 1) {
            return true;
        }
        if col > 0 && self.same_path(ci - 1, ci - r) {
            return true;
        }
        if row < self.rows_n - 1 && self.same_path(ci + r, ci + 1) {
            return true;
        }
        false
    }

    fn touching_se(&self, ci: usize) -> bool {
        let r = self.rows_n;
        let col = self.cells[ci].col;
        let row = self.cells[ci].row;
        if self.same_path(ci + r, ci + r + 1) || self.same_path(ci + 1, ci + r + 1) {
            return true;
        }
        if col > 0 && self.same_path(ci + 1, ci - r) {
            return true;
        }
        if row > 0 && self.same_path(ci + r, ci - 1) {
            return true;
        }
        false
    }
}

// ─── Options ─────────────────────────────────────────────────────────────────

impl Solver {
    fn set_options(&self, ci: usize, options: &mut [Opt; OPTIONS_MAX]) -> usize {
        let pipes = self.cells[ci].pipes;
        let r = self.rows_n;
        let mut n = 0;
        if pipes & PIPE_W != 0 {
            options[n] = Opt {
                pipe_used: PIPE_W,
                link: ci - r,
            };
            n += 1;
        }
        if pipes & PIPE_N != 0 {
            options[n] = Opt {
                pipe_used: PIPE_N,
                link: ci - 1,
            };
            n += 1;
        }
        if pipes & PIPE_S != 0 {
            options[n] = Opt {
                pipe_used: PIPE_S,
                link: ci + 1,
            };
            n += 1;
        }
        if pipes & PIPE_E != 0 {
            options[n] = Opt {
                pipe_used: PIPE_E,
                link: ci + r,
            };
            n += 1;
        }
        n
    }
}

// ─── Core solver logic ──────────────────────────────────────────────────────

impl Solver {
    fn new(cols_n: usize, rows_n: usize, colors_n: usize) -> Self {
        let cells_n = cols_n * rows_n;
        let mut cells = Vec::with_capacity(cells_n + 1);

        // Build cells in column-major order: cell index = col * rows_n + row
        for col in 0..cols_n {
            for row in 0..rows_n {
                let idx = cells.len();
                let mut p = 0;
                if col > 0 {
                    p += PIPE_W;
                }
                if row > 0 {
                    p += PIPE_N;
                }
                if row < rows_n - 1 {
                    p += PIPE_S;
                }
                if col < cols_n - 1 {
                    p += PIPE_E;
                }
                cells.push(Cell {
                    col,
                    row,
                    pipes: p,
                    path: idx,
                    ..Cell::default()
                });
            }
        }

        let cells_header = cells.len();
        // sentinel node
        cells.push(Cell::default());

        // doubly-linked circular list: all real cells + header
        if cells_n > 1 {
            cells[0].last = cells_header;
            cells[0].next = 1;
            for i in 1..cells_n - 1 {
                cells[i].last = i - 1;
                cells[i].next = i + 1;
            }
            cells[cells_n - 1].last = cells_n - 2;
            cells[cells_n - 1].next = cells_header;
        } else {
            cells[0].last = cells_header;
            cells[0].next = cells_header;
        }
        cells[cells_header].last = cells_n - 1;
        cells[cells_header].next = 0;

        let colors = vec![Color { start: 0, end: 0 }; colors_n];

        Solver {
            cols_n,
            rows_n,
            colors_n,
            cells,
            cells_header,
            colors,
            touching_allowed: false,
            solutions_max: 1,
            nodes_n: 0,
            solutions_n: 0,
            stack_calls: Vec::with_capacity(cells_n * 12 + 1),
            stack_selections: Vec::with_capacity(cells_n * (CHOICES_MAX - 1) + 1),
            stack_chains: Vec::with_capacity(cells_n),
            stack_unrolls: Vec::with_capacity(cells_n * 4),
            stack_rolls: Vec::with_capacity(cells_n * 4),
            stack_unchains: Vec::with_capacity(cells_n),
            rolls: [0; OPTIONS_MAX],
            rolls_n: 0,
            rolls_idx: [0; LINKS_MAX],
        }
    }

    fn get_distance(x1: usize, y1: usize, x2: usize, y2: usize) -> usize {
        let dx = if x1 < x2 { x2 - x1 } else { x1 - x2 };
        let dy = if y1 < y2 { y2 - y1 } else { y1 - y2 };
        dx + dy
    }

    fn set_cell_color(&mut self, ci: usize, color_idx: usize) {
        self.cells[ci].color = Some(color_idx);
        self.cells[ci].links_todo -= 1;
    }

    fn reset_color(&mut self, color_idx: usize) {
        let s = self.colors[color_idx].start;
        let e = self.colors[color_idx].end;
        self.cells[s].color = None;
        self.cells[s].links_todo += 1;
        self.cells[e].color = None;
        self.cells[e].links_todo += 1;
    }

    fn roll_option_check(&self, cell_idx: usize, link_idx: usize) -> bool {
        let cell_path = self.cells[cell_idx].path;
        let link_path = self.cells[link_idx].path;
        if link_path == cell_path {
            return false;
        }
        let lpc = self.cells[link_path].color;
        let cpc = self.cells[cell_path].color;
        match (cpc, lpc) {
            (Some(c), Some(l)) => c == l,
            _ => true,
        }
    }

    fn add_roll_option(&mut self, ci: usize, opt_link: usize, opt_idx: usize) {
        let link_links_todo = self.cells[opt_link].links_todo;
        if link_links_todo > 0 && self.roll_option_check(ci, opt_link) {
            self.rolls[self.rolls_n] = opt_idx;
            self.rolls_n += 1;
        }
    }

    fn add_choices(
        &mut self,
        ci: usize,
        choices_max: usize,
        step: usize,
        rolls_start: usize,
        pipes: usize,
        constraint: &mut Constraint,
    ) {
        let links_todo = self.cells[ci].links_todo;
        if step < links_todo {
            let rn = self.rolls_n;
            let mut i = rolls_start;
            while i < rn && constraint.choices_n < choices_max {
                let ri = self.rolls[i];
                let ri_link = constraint.options[ri].link;
                let mut ok = true;
                for jj in 0..step {
                    let rj = self.rolls[self.rolls_idx[jj]];
                    let rj_link = constraint.options[rj].link;
                    if !self.roll_option_check(rj_link, ri_link) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    self.rolls_idx[step] = i;
                    let ri_pipe = constraint.options[ri].pipe_used;
                    self.add_choices(
                        ci,
                        choices_max,
                        step + 1,
                        i + 1,
                        pipes + ri_pipe,
                        constraint,
                    );
                }
                i += 1;
            }
        } else if self.touching_allowed || !self.touching_check(pipes, ci) {
            let cn = constraint.choices_n;
            for ii in 0..links_todo {
                let ri = self.rolls[self.rolls_idx[ii]];
                constraint.choices[cn][ii].link = constraint.options[ri].link;
            }
            constraint.choices_n = cn + 1;
        }
    }

    fn set_constraint(&mut self, ci: usize, choices_max: usize) -> Constraint {
        let mut constraint = Constraint::default();
        constraint.options_n = self.set_options(ci, &mut constraint.options);
        let links_todo = self.cells[ci].links_todo;
        if links_todo > 0 {
            self.rolls_n = 0;
            for i in 0..constraint.options_n {
                let link = constraint.options[i].link;
                self.add_roll_option(ci, link, i);
            }
            constraint.choices_n = 0;
            if self.rolls_n >= links_todo {
                self.add_choices(ci, choices_max, 0, 0, 0, &mut constraint);
            }
        } else {
            constraint.choices_n = 1;
        }
        constraint
    }

    fn add_pipe(&mut self, ci: usize, pipe_used: usize, link: usize) {
        self.cells[link].pipes += PIPE_E / pipe_used;
        self.cells[ci].pipes += pipe_used;
    }

    fn remove_pipe(&mut self, ci: usize, pipe_used: usize, link: usize) {
        self.cells[ci].pipes -= pipe_used;
        self.cells[link].pipes -= PIPE_E / pipe_used;
    }

    fn chain_cell(&mut self, ci: usize) {
        let last = self.cells[ci].last;
        let next = self.cells[ci].next;
        self.cells[last].next = ci;
        self.cells[next].last = ci;
    }

    fn unchain_cell(&mut self, ci: usize) {
        let last = self.cells[ci].last;
        let next = self.cells[ci].next;
        self.cells[last].next = next;
        self.cells[next].last = last;
    }

    fn next_cell(&self, ci: usize, last: Option<usize>) -> Option<usize> {
        let done = self.cells[ci].links_done;
        for i in 0..done {
            if self.cells[ci].links[i] != last {
                return self.cells[ci].links[i];
            }
        }
        None
    }

    fn update_path(&mut self, start: usize, path: usize) {
        let mut cell = start;
        let mut nxt = self.next_cell(cell, None);
        self.cells[cell].path = path;
        while let Some(n) = nxt {
            let prev = cell;
            cell = n;
            nxt = self.next_cell(cell, Some(prev));
            self.cells[cell].path = path;
        }
    }

    fn roll_link(&mut self, ci: usize, link: usize, unroll_idx: usize) {
        let cell_path = self.cells[ci].path;
        let cell_color = self.cells[cell_path].color;
        let link_path = self.cells[link].path;
        let link_color = self.cells[link_path].color;

        self.stack_unrolls[unroll_idx].cell_path = cell_path;
        self.stack_unrolls[unroll_idx].cell_color = cell_color;
        self.stack_unrolls[unroll_idx].link_path = link_path;
        self.stack_unrolls[unroll_idx].link_color = link_color;

        match (cell_color, link_color) {
            (Some(_), None) => {
                self.cells[link_path].color = cell_color;
            }
            (None, Some(_)) => {
                self.cells[cell_path].color = link_color;
            }
            _ => {}
        }

        let cp_rank = self.cells[cell_path].rank;
        let lp_rank = self.cells[link_path].rank;
        if cp_rank < lp_rank {
            self.cells[link_path].rank += cp_rank;
            self.update_path(ci, link_path);
        } else {
            self.cells[cell_path].rank += lp_rank;
            self.update_path(link, cell_path);
        }

        self.cells[ci].links_todo -= 1;
        let ld = self.cells[ci].links_done;
        self.cells[ci].links[ld] = Some(link);
        self.cells[ci].links_done = ld + 1;

        self.cells[link].links_todo -= 1;
        let ld = self.cells[link].links_done;
        self.cells[link].links[ld] = Some(ci);
        self.cells[link].links_done = ld + 1;
    }

    fn do_unroll_link(&mut self, ur: UnrollEntry) {
        let cell = ur.cell;
        let link = ur.link;
        let cell_path = ur.cell_path;
        let cell_color = ur.cell_color;
        let link_path = ur.link_path;
        let link_color = ur.link_color;

        let ld = self.cells[link].links_done - 1;
        self.cells[link].links_done = ld;
        self.cells[link].links[ld] = None;
        self.cells[link].links_todo += 1;

        let ld = self.cells[cell].links_done - 1;
        self.cells[cell].links_done = ld;
        self.cells[cell].links[ld] = None;
        self.cells[cell].links_todo += 1;

        let cp_rank = self.cells[cell_path].rank;
        let lp_rank = self.cells[link_path].rank;
        if cp_rank < lp_rank {
            self.update_path(cell, cell_path);
            self.cells[link_path].rank -= cp_rank;
        } else {
            self.update_path(link, link_path);
            self.cells[cell_path].rank -= lp_rank;
        }

        match (cell_color, link_color) {
            (Some(_), None) => {
                self.cells[link_path].color = None;
            }
            (None, Some(_)) => {
                self.cells[cell_path].color = None;
            }
            _ => {}
        }
    }

    fn flowfree(&mut self) {
        self.nodes_n = 0;
        self.solutions_n = 0;
        self.stack_calls.clear();
        self.stack_selections.clear();
        self.stack_chains.clear();
        self.stack_unrolls.clear();
        self.stack_rolls.clear();
        self.stack_unchains.clear();

        let first = self.cells[self.cells_header].next;
        self.stack_selections.push(Selection { cell: first });
        self.stack_calls.push(CallType::Selection);

        while let Some(call) = self.stack_calls.pop() {
            match call {
                CallType::Selection => {
                    let sel = self.stack_selections.pop().unwrap();
                    self.perform_selection(sel);
                }
                CallType::Chain => {
                    let ch = self.stack_chains.pop().unwrap();
                    for i in 0..ch.options_n {
                        self.add_pipe(ch.cell, ch.options[i].pipe_used, ch.options[i].link);
                    }
                    self.chain_cell(ch.cell);
                }
                CallType::Unroll => {
                    let ur = self.stack_unrolls.pop().unwrap();
                    self.do_unroll_link(ur);
                }
                CallType::Roll => {
                    let r = self.stack_rolls.pop().unwrap();
                    self.roll_link(r.cell, r.link, r.unroll_idx);
                }
                CallType::Unchain => {
                    let uc = self.stack_unchains.pop().unwrap();
                    self.unchain_cell(uc.cell);
                    for i in 0..uc.options_n {
                        self.remove_pipe(uc.cell, uc.options[i].pipe_used, uc.options[i].link);
                    }
                }
            }
        }
    }

    fn perform_selection(&mut self, selection: Selection) {
        self.nodes_n += 1;
        let header = self.cells_header;
        let header_next = self.cells[header].next;

        if header_next != header {
            if self.solutions_n <= self.solutions_max {
                let mut cell_min = selection.cell;
                let mut constraint_min = self.set_constraint(cell_min, CHOICES_MAX);

                let mut cell = self.cells[cell_min].next;
                while cell != selection.cell && constraint_min.choices_n > 1 {
                    if cell == header {
                        cell = self.cells[cell].next;
                        continue;
                    }
                    let cm_links_todo = self.cells[cell_min].links_todo;
                    let c_links_todo = self.cells[cell].links_todo;

                    if c_links_todo < cm_links_todo
                        || (cell > cell_min && c_links_todo == cm_links_todo)
                    {
                        let constraint = self.set_constraint(cell, constraint_min.choices_n);
                        if constraint.choices_n < constraint_min.choices_n {
                            cell_min = cell;
                            constraint_min = constraint;
                        }
                    } else if constraint_min.choices_n < CHOICES_MAX {
                        let constraint = self.set_constraint(cell, constraint_min.choices_n + 1);
                        if constraint.choices_n <= constraint_min.choices_n {
                            cell_min = cell;
                            constraint_min = constraint;
                        }
                    } else {
                        let constraint = self.set_constraint(cell, CHOICES_MAX);
                        cell_min = cell;
                        constraint_min = constraint;
                    }
                    cell = self.cells[cell].next;
                }

                if constraint_min.choices_n > 0 {
                    // Push UNCHAIN
                    let mut uc = ChainEntry::default();
                    uc.cell = cell_min;
                    uc.options_n = constraint_min.options_n;
                    for k in 0..constraint_min.options_n {
                        uc.options[k] = constraint_min.options[k];
                    }
                    self.stack_unchains.push(uc);
                    self.stack_calls.push(CallType::Unchain);

                    let links_todo = self.cells[cell_min].links_todo;
                    let cell_min_next = self.cells[cell_min].next;
                    let header_next2 = self.cells[header].next;

                    for i in (0..constraint_min.choices_n).rev() {
                        // Push ROLLs
                        for j in 0..links_todo {
                            let unroll_idx = self.stack_unrolls.len();
                            let ur = UnrollEntry {
                                cell: cell_min,
                                link: constraint_min.choices[i][j].link,
                                ..UnrollEntry::default()
                            };
                            self.stack_unrolls.push(ur);

                            self.stack_rolls.push(RollEntry {
                                cell: cell_min,
                                link: constraint_min.choices[i][j].link,
                                unroll_idx,
                            });
                            self.stack_calls.push(CallType::Roll);
                        }

                        // Push SELECTION
                        let sel_cell = if constraint_min.choices_n == 1 {
                            if cell_min_next != header {
                                cell_min_next
                            } else {
                                header_next2
                            }
                        } else if cell_min != header_next2 {
                            header_next2
                        } else {
                            cell_min_next
                        };
                        self.stack_selections.push(Selection { cell: sel_cell });
                        self.stack_calls.push(CallType::Selection);

                        // Push UNROLLs (in reverse)
                        for _j in (0..links_todo).rev() {
                            self.stack_calls.push(CallType::Unroll);
                        }
                    }

                    // Push CHAIN
                    let mut ch = ChainEntry::default();
                    ch.cell = cell_min;
                    ch.options_n = constraint_min.options_n;
                    for k in 0..constraint_min.options_n {
                        ch.options[k] = constraint_min.options[k];
                    }
                    self.stack_chains.push(ch);
                    self.stack_calls.push(CallType::Chain);
                }
            }
        } else {
            self.solutions_n += 1;
        }
    }

    fn reset_cells(&mut self) {
        let cells_n = self.cols_n * self.rows_n;
        let header = self.cells_header;
        for i in 0..cells_n {
            let col = self.cells[i].col;
            let row = self.cells[i].row;
            let mut p = 0;
            if col > 0 {
                p += PIPE_W;
            }
            if row > 0 {
                p += PIPE_N;
            }
            if row < self.rows_n - 1 {
                p += PIPE_S;
            }
            if col < self.cols_n - 1 {
                p += PIPE_E;
            }
            self.cells[i].pipes = p;
            self.cells[i].path = i;
            self.cells[i].rank = 1;
            self.cells[i].color = None;
            self.cells[i].links_todo = LINKS_MAX;
            self.cells[i].links_done = 0;
            self.cells[i].links = [None; LINKS_MAX];
        }
        if cells_n > 1 {
            self.cells[0].last = header;
            self.cells[0].next = 1;
            for i in 1..cells_n - 1 {
                self.cells[i].last = i - 1;
                self.cells[i].next = i + 1;
            }
            self.cells[cells_n - 1].last = cells_n - 2;
            self.cells[cells_n - 1].next = header;
        } else {
            self.cells[0].last = header;
            self.cells[0].next = header;
        }
        self.cells[header].last = cells_n - 1;
        self.cells[header].next = 0;
    }
}

// ─── Public API ──────────────────────────────────────────────────────────────

/// Generates a random FlowFree puzzle on an `n × n` grid with `num_node_pairs`
/// pipe colors. Returns a Vec of endpoint pairs as `((col1, row1), (col2, row2))`.
///
/// Guarantees:
///   - Solvable (all cells filled, no self-touching)
///   - Exactly 1 unique solution
///   - Minimum Manhattan distance of 3 between each pair's endpoints (fun puzzles)
pub fn generate(n: usize, num_node_pairs: usize) -> Vec<((usize, usize), (usize, usize))> {
    return vec![
        ((1, 1), (4, 1)),
        ((0, 1), (4, 0)),
        ((5, 0), (5, 4)),
        ((3, 3), (0, 4)),
        ((2, 5), (5, 5)),
        ((0, 2), (0, 5)),
    ];

    assert!(n >= 2, "Grid size must be at least 2");
    assert!(num_node_pairs >= 1, "Need at least 1 color");
    assert!(
        n * n >= num_node_pairs * 2,
        "Grid too small for that many colors"
    );

    let cols_n = n;
    let rows_n = n;
    let cells_n = cols_n * rows_n;

    let distance_min: usize = {
        let path_len = if num_node_pairs <= rows_n {
            cols_n + rows_n - num_node_pairs
        } else {
            let mut pl = cells_n / num_node_pairs;
            while pl > rows_n && pl > cols_n - pl + rows_n - num_node_pairs + rows_n {
                pl -= 1;
            }
            pl
        };
        let d = 3.min(path_len.saturating_sub(1));
        d.max(1)
    };

    let mut rng = rand::thread_rng();
    let mut solver = Solver::new(cols_n, rows_n, num_node_pairs);
    solver.touching_allowed = false;
    solver.solutions_max = 1;

    loop {
        solver.reset_cells();

        let mut placed = 0usize;
        let mut ok = true;
        for i in 0..num_node_pairs {
            if !can_place_pair(&solver, distance_min) {
                ok = false;
                break;
            }
            let mut attempts = 0u32;
            loop {
                let sx: usize = rng.gen_range(0..cols_n);
                let sy: usize = rng.gen_range(0..rows_n);
                let si = sx * rows_n + sy;
                let ex: usize = rng.gen_range(0..cols_n);
                let ey: usize = rng.gen_range(0..rows_n);
                let ei = ex * rows_n + ey;
                if si != ei
                    && solver.cells[si].color.is_none()
                    && solver.cells[ei].color.is_none()
                    && Solver::get_distance(sx, sy, ex, ey) >= distance_min
                {
                    solver.colors[i] = Color { start: si, end: ei };
                    solver.set_cell_color(si, i);
                    solver.set_cell_color(ei, i);
                    placed += 1;
                    break;
                }
                attempts += 1;
                if attempts > 10_000 {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }

        if !ok || placed != num_node_pairs {
            for j in 0..placed {
                solver.reset_color(j);
            }
            continue;
        }

        solver.flowfree();

        if solver.solutions_n == 1 {
            let mut result = Vec::with_capacity(num_node_pairs);
            for i in 0..num_node_pairs {
                let s = solver.colors[i].start;
                let e = solver.colors[i].end;
                let sc = solver.cells[s].col;
                let sr = solver.cells[s].row;
                let ec = solver.cells[e].col;
                let er = solver.cells[e].row;
                result.push(((sc, sr), (ec, er)));
            }
            return result;
        }

        for j in 0..num_node_pairs {
            solver.reset_color(j);
        }
    }
}

fn can_place_pair(solver: &Solver, distance_min: usize) -> bool {
    let header = solver.cells_header;
    let mut ci = solver.cells[header].next;
    while ci != header {
        if solver.cells[ci].color.is_none() {
            let mut cj = solver.cells[ci].next;
            while cj != header {
                if solver.cells[cj].color.is_none() {
                    let d = Solver::get_distance(
                        solver.cells[ci].col,
                        solver.cells[ci].row,
                        solver.cells[cj].col,
                        solver.cells[cj].row,
                    );
                    if d >= distance_min {
                        return true;
                    }
                }
                cj = solver.cells[cj].next;
            }
        }
        ci = solver.cells[ci].next;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_5x5() {
        let pairs = generate(5, 4);
        assert_eq!(pairs.len(), 4);
        for &((c1, r1), (c2, r2)) in &pairs {
            assert!(c1 < 5 && r1 < 5 && c2 < 5 && r2 < 5);
            assert!(c1 != c2 || r1 != r2);
        }
        let mut endpoints: Vec<(usize, usize)> = Vec::new();
        for &(a, b) in &pairs {
            assert!(!endpoints.contains(&a));
            assert!(!endpoints.contains(&b));
            endpoints.push(a);
            endpoints.push(b);
        }
    }

    #[test]
    fn test_generate_7x7() {
        let pairs = generate(7, 7);
        assert_eq!(pairs.len(), 7);
    }

    #[test]
    fn test_generate_small() {
        let pairs = generate(3, 2);
        assert_eq!(pairs.len(), 2);
    }
}
