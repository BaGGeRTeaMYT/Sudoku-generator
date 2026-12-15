mod sudoku;

use macroquad::prelude::*;
use sudoku::{generate_puzzle, Board, Puzzle, SIZE};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

const WINDOW_WIDTH: i32 = 980;
const WINDOW_HEIGHT: i32 = 800;
const BOARD_X: f32 = 34.0;
const BOARD_Y: f32 = 82.0;
const CELL: f32 = 62.0;
const BOARD_SIZE: f32 = CELL * SIZE as f32;
const PANEL_X: f32 = 650.0;

const INK: Color = Color::new(0.12, 0.17, 0.22, 1.0);
const MUTED: Color = Color::new(0.42, 0.48, 0.54, 1.0);
const PAPER: Color = Color::new(0.97, 0.98, 0.99, 1.0);
const BLUE: Color = Color::new(0.19, 0.39, 0.73, 1.0);
const PALE_BLUE: Color = Color::new(0.87, 0.92, 0.99, 1.0);
const PALE_RED: Color = Color::new(1.0, 0.88, 0.87, 1.0);
const GREEN: Color = Color::new(0.14, 0.51, 0.34, 1.0);
const PENCIL_INK: Color = Color::new(0.34, 0.39, 0.45, 1.0);

struct Game {
    puzzle: Puzzle,
    board: Board,
    pencil_marks: [[u16; SIZE]; SIZE],
    selected: Option<(usize, usize)>,
    highlight_mode: bool,
    highlighted_number: Option<u8>,
    pencil_mode: bool,
    mistakes: u32,
    hints: u32,
    status: String,
    started_at: f64,
    finished_at: Option<f64>,
    solved: bool,
    next_puzzle: Option<Puzzle>,
    generation_receiver: Option<Receiver<Puzzle>>,
    pending_new_game: bool,
}

impl Game {
    fn new() -> Self {
        let puzzle = generate_puzzle();
        let board = puzzle.board;
        let mut game = Self {
            puzzle,
            board,
            pencil_marks: [[0; SIZE]; SIZE],
            selected: None,
            highlight_mode: false,
            highlighted_number: None,
            pencil_mode: false,
            mistakes: 0,
            hints: 0,
            status: "New puzzle — good luck!".to_owned(),
            started_at: get_time(),
            finished_at: None,
            solved: false,
            next_puzzle: None,
            generation_receiver: None,
            pending_new_game: false,
        };
        game.start_background_generation();
        game
    }

    fn new_game(&mut self) {
        self.collect_background_game();
        if self.next_puzzle.is_some() {
            self.activate_next_game();
        } else {
            self.pending_new_game = true;
            self.status = "Preparing the next puzzle...".to_owned();
        }
    }

    fn start_background_generation(&mut self) {
        if self.generation_receiver.is_some() || self.next_puzzle.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("sudoku-generator".to_owned())
            .spawn(move || {
                let _ = sender.send(generate_puzzle());
            })
            .expect("failed to start puzzle generator thread");
        self.generation_receiver = Some(receiver);
    }

    fn collect_background_game(&mut self) {
        let result = self
            .generation_receiver
            .as_ref()
            .map(Receiver::try_recv);
        match result {
            Some(Ok(puzzle)) => {
                self.generation_receiver = None;
                self.next_puzzle = Some(puzzle);
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.generation_receiver = None;
                self.status = "Could not prepare a puzzle; trying again...".to_owned();
                self.start_background_generation();
            }
            Some(Err(TryRecvError::Empty)) | None => {}
        }
    }

    fn activate_next_game(&mut self) {
        if let Some(puzzle) = self.next_puzzle.take() {
            let board = puzzle.board;
            self.puzzle = puzzle;
            self.board = board;
            self.pencil_marks = [[0; SIZE]; SIZE];
            self.selected = None;
            self.highlight_mode = false;
            self.highlighted_number = None;
            self.solved = false;
            self.mistakes = 0;
            self.hints = 0;
            self.status = "New puzzle — good luck!".to_owned();
            self.started_at = get_time();
            self.finished_at = None;
            self.pending_new_game = false;
            self.start_background_generation();
        }
    }

    fn update_background_generation(&mut self) {
        self.collect_background_game();
        if self.pending_new_game && self.next_puzzle.is_some() {
            self.activate_next_game();
        }
    }

    fn reset(&mut self) {
        self.pending_new_game = false;
        self.board = self.puzzle.board;
        self.pencil_marks = [[0; SIZE]; SIZE];
        self.selected = None;
        self.highlight_mode = false;
        self.highlighted_number = None;
        self.mistakes = 0;
        self.hints = 0;
        self.solved = false;
        self.finished_at = None;
        self.started_at = get_time();
        self.status = "Puzzle reset".to_owned();
    }

    fn enter_number(&mut self, value: u8) {
        if self.solved {
            return;
        }
        let Some((row, col)) = self.selected else {
            return;
        };
        if self.puzzle.board[row][col] != 0 {
            return;
        }

        if self.pencil_mode {
            self.pencil_marks[row][col] ^= 1 << value;
            return;
        }

        if self.board[row][col] == value {
            return;
        }
        self.board[row][col] = value;
        self.pencil_marks[row][col] = 0;
        if self.puzzle.solution[row][col] == value {
            self.status = "Correct".to_owned();
            self.remove_peer_marks(row, col, value);
            self.check_complete();
        } else {
            self.mistakes += 1;
            self.status = "That number is incorrect".to_owned();
        }
    }

    fn clear_selected(&mut self) {
        if let Some((row, col)) = self.selected {
            if self.puzzle.board[row][col] == 0 && !self.solved {
                self.board[row][col] = 0;
                self.status = "Number cleared".to_owned();
            }
        }
    }

    fn toggle_number_highlight(&mut self) {
        let number = self
            .selected
            .map(|(row, col)| self.board[row][col])
            .unwrap_or(0);
        self.toggle_highlight_number(number);
    }

    fn toggle_highlight_number(&mut self, number: u8) {
        if number == 0 || (self.highlight_mode && self.highlighted_number == Some(number)) {
            self.highlight_mode = false;
            self.highlighted_number = None;
        } else {
            self.highlight_mode = true;
            self.highlighted_number = Some(number);
        }
    }

    fn select_highlight_number(&mut self, number: u8) {
        self.highlight_mode = true;
        self.highlighted_number = Some(number);
    }

    fn clear_peer_pencil_marks(&mut self) {
        let Some((row, col)) = self.selected else {
            return;
        };
        let value = self.board[row][col].max(self.puzzle.board[row][col]);
        if value == 0 {
            return;
        }

        for index in 0..SIZE {
            self.pencil_marks[row][index] &= !(1 << value);
            self.pencil_marks[index][col] &= !(1 << value);
        }
        let box_row = row / 3 * 3;
        let box_col = col / 3 * 3;
        for r in box_row..box_row + 3 {
            for c in box_col..box_col + 3 {
                self.pencil_marks[r][c] &= !(1 << value);
            }
        }
    }

    fn check(&mut self) {
        let empty = self.board.iter().flatten().filter(|&&value| value == 0).count();
        if empty > 0 {
            self.status = format!("{empty} cell{} left to fill", if empty == 1 { "" } else { "s" });
        } else if self.board == self.puzzle.solution {
            self.complete("Puzzle solved! Great work!");
        } else {
            self.status = "Some numbers are incorrect — check the red cells".to_owned();
        }
    }

    fn check_complete(&mut self) {
        if self.board.iter().flatten().all(|&value| value != 0) {
            self.check();
        }
    }

    fn complete(&mut self, message: &str) {
        self.solved = true;
        self.finished_at = Some(get_time());
        self.status = message.to_owned();
    }

    fn solve(&mut self) {
        self.board = self.puzzle.solution;
        self.complete("Solution revealed");
    }

    fn hint(&mut self) {
        if self.solved {
            self.status = "Select an empty cell to get a hint".to_owned();
            return;
        }
        let Some((row, col)) = self.selected else {
            self.status = "Select an empty cell to get a hint".to_owned();
            return;
        };
        if self.puzzle.board[row][col] != 0 || self.board[row][col] != 0 {
            self.status = "Choose an empty cell for a hint".to_owned();
            return;
        }
        let value = self.puzzle.solution[row][col];
        self.board[row][col] = value;
        self.pencil_marks[row][col] = 0;
        self.remove_peer_marks(row, col, value);
        self.hints += 1;
        self.status = "Hint revealed".to_owned();
        self.check_complete();
    }

    fn remove_peer_marks(&mut self, row: usize, col: usize, value: u8) {
        for index in 0..SIZE {
            self.pencil_marks[row][index] &= !(1 << value);
            self.pencil_marks[index][col] &= !(1 << value);
        }
        let box_row = row / 3 * 3;
        let box_col = col / 3 * 3;
        for r in box_row..box_row + 3 {
            for c in box_col..box_col + 3 {
                self.pencil_marks[r][c] &= !(1 << value);
            }
        }
    }

    fn elapsed(&self) -> u64 {
        (self.finished_at.unwrap_or_else(get_time) - self.started_at).max(0.0) as u64
    }

    fn number_complete(&self, number: u8) -> bool {
        self.board
            .iter()
            .zip(self.puzzle.solution.iter())
            .flat_map(|(board_row, solution_row)| board_row.iter().zip(solution_row.iter()))
            .filter(|(board_value, solution_value)| {
                **board_value == number && **solution_value == number
            })
            .count()
            == SIZE
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Sudoku Generator".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!(
        "../assets/fonts/Ubuntu[wdth,wght].ttf"
    ))
    .expect("failed to load bundled Pygame-compatible font");
    set_default_font(font);

    let mut game = Game::new();
    loop {
        game.update_background_generation();
        handle_input(&mut game);
        draw_game(&game);
        next_frame().await;
    }
}

fn handle_input(game: &mut Game) {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();
        if (BOARD_X..BOARD_X + BOARD_SIZE).contains(&x)
            && (BOARD_Y..BOARD_Y + BOARD_SIZE).contains(&y)
        {
            let col = ((x - BOARD_X) / CELL) as usize;
            let row = ((y - BOARD_Y) / CELL) as usize;
            game.selected = Some((row, col));
        } else if let Some(number) = number_at(x, y) {
            if !game.number_complete(number) {
                game.select_highlight_number(number);
            }
        } else if let Some(action) = button_at(x, y) {
            perform_action(game, action);
        } else if pencil_button().contains(vec2(x, y)) {
            game.pencil_mode = !game.pencil_mode;
        } else {
            game.selected = None;
        }
    }

    if is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift) {
        game.toggle_number_highlight();
    }

    let control_down =
        is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    if let Some(number) = number_from_key() {
        if control_down {
            game.toggle_highlight_number(number);
        } else {
            game.enter_number(number);
        }
    }

    if is_key_pressed(KeyCode::N) {
        game.new_game();
    } else if is_key_pressed(KeyCode::R) {
        game.reset();
    } else if is_key_pressed(KeyCode::H) {
        game.hint();
    } else if is_key_pressed(KeyCode::C) {
        game.check();
    } else if is_key_pressed(KeyCode::Space) {
        game.pencil_mode = !game.pencil_mode;
    } else if is_key_pressed(KeyCode::Escape) {
        game.selected = None;
    } else if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
        game.clear_selected();
    } else if is_key_pressed(KeyCode::Q) {
        game.clear_peer_pencil_marks();
    }

    if let Some((row, col)) = game.selected {
        let movement = if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            Some((0isize, 1isize))
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            Some((0, -1))
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            Some((1, 0))
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            Some((-1, 0))
        } else {
            None
        };
        if let Some((dr, dc)) = movement {
            let next_row = (row as isize + dr).clamp(0, 8) as usize;
            let next_col = (col as isize + dc).clamp(0, 8) as usize;
            game.selected = Some((next_row, next_col));
        }
    }
}

fn number_from_key() -> Option<u8> {
    const DIGITS: [(KeyCode, KeyCode); 9] = [
        (KeyCode::Key1, KeyCode::Kp1),
        (KeyCode::Key2, KeyCode::Kp2),
        (KeyCode::Key3, KeyCode::Kp3),
        (KeyCode::Key4, KeyCode::Kp4),
        (KeyCode::Key5, KeyCode::Kp5),
        (KeyCode::Key6, KeyCode::Kp6),
        (KeyCode::Key7, KeyCode::Kp7),
        (KeyCode::Key8, KeyCode::Kp8),
        (KeyCode::Key9, KeyCode::Kp9),
    ];
    DIGITS
        .iter()
        .position(|(main_key, keypad_key)| {
            is_key_pressed(*main_key) || is_key_pressed(*keypad_key)
        })
        .map(|index| index as u8 + 1)
}

#[derive(Clone, Copy)]
enum Action {
    New,
    Check,
    Hint,
    Reset,
    Solve,
}

fn perform_action(game: &mut Game, action: Action) {
    match action {
        Action::New => game.new_game(),
        Action::Check => game.check(),
        Action::Hint => game.hint(),
        Action::Reset => game.reset(),
        Action::Solve => game.solve(),
    }
}

fn number_at(x: f32, y: f32) -> Option<u8> {
    let origin = vec2(PANEL_X + 19.0, 172.0);
    for number in 1..=9 {
        let index = number - 1;
        let center = vec2(origin.x + (index % 3) as f32 * 67.0, origin.y + (index / 3) as f32 * 67.0);
        if center.distance(vec2(x, y)) <= 25.0 {
            return Some(number);
        }
    }
    None
}

fn button_at(x: f32, y: f32) -> Option<Action> {
    let labels = [
        (Action::New, Rect::new(BOARD_X, 690.0, 104.0, 42.0)),
        (Action::Check, Rect::new(BOARD_X + 112.0, 690.0, 104.0, 42.0)),
        (Action::Hint, Rect::new(BOARD_X + 224.0, 690.0, 104.0, 42.0)),
        (Action::Reset, Rect::new(BOARD_X + 336.0, 690.0, 104.0, 42.0)),
        (Action::Solve, Rect::new(BOARD_X + 448.0, 690.0, 104.0, 42.0)),
    ];
    labels.into_iter().find_map(|(action, rect)| rect.contains(vec2(x, y)).then_some(action))
}

fn pencil_button() -> Rect {
    Rect::new(PANEL_X + 10.0, 414.0, 222.0, 42.0)
}

fn draw_game(game: &Game) {
    clear_background(PAPER);
    draw_text("SUDOKU", BOARD_X, 43.0, 34.0, INK);
    draw_text("A fresh puzzle, every time.", BOARD_X, 68.0, 17.0, MUTED);
    draw_board(game);
    draw_panel(game);
    draw_buttons(game);
    draw_text(
        &game.status,
        BOARD_X,
        770.0,
        21.0,
        if game.solved { GREEN } else { BLUE },
    );
}

fn draw_board(game: &Game) {
    let related = game.selected;

    for row in 0..SIZE {
        for col in 0..SIZE {
            let x = BOARD_X + col as f32 * CELL;
            let y = BOARD_Y + row as f32 * CELL;
            let mut background = WHITE;
            if let Some((selected_row, selected_col)) = related {
                if row == selected_row || col == selected_col
                    || (row / 3 == selected_row / 3 && col / 3 == selected_col / 3)
                {
                    background = Color::new(0.93, 0.96, 1.0, 1.0);
                }
            }
            if game.board[row][col] != 0 && game.board[row][col] != game.puzzle.solution[row][col] {
                background = PALE_RED;
            } else if game.highlight_mode
                && game.highlighted_number == Some(game.board[row][col])
                && game.board[row][col] != 0
            {
                background = Color::new(0.89, 0.91, 0.94, 1.0);
            } else if game.selected == Some((row, col)) {
                background = PALE_BLUE;
            }
            draw_rectangle(x, y, CELL, CELL, background);

            let value = game.board[row][col];
            if value != 0 {
                let color = if game.puzzle.board[row][col] != 0 { INK } else if game.solved { GREEN } else { BLUE };
                let text = value.to_string();
                let dimensions = measure_text(&text, None, 40, 1.0);
                let text_x = x + (CELL - dimensions.width) / 2.0;
                let text_y = y + (CELL - dimensions.height) / 2.0 + dimensions.offset_y;
                draw_text(&text, text_x, text_y, 40.0, color);
            } else {
                for mark in 1..=9 {
                    if game.pencil_marks[row][col] & (1 << mark) != 0 {
                        let mark_row = (mark - 1) / 3;
                        let mark_col = (mark - 1) % 3;
                        let mini_cell = CELL / 3.0;
                        let mark_text = mark.to_string();
                        let dimensions = measure_text(&mark_text, None, 20, 1.0);
                        let mini_x = x + mark_col as f32 * mini_cell;
                        let mini_y = y + mark_row as f32 * mini_cell;
                        let px = mini_x + (mini_cell - dimensions.width) / 2.0;
                        let py = mini_y + (mini_cell - dimensions.height) / 2.0
                            + dimensions.offset_y;
                        let color = if game.highlight_mode
                            && game.highlighted_number == Some(mark)
                        {
                            BLUE
                        } else {
                            PENCIL_INK
                        };
                        draw_text(mark_text, px, py, 20.0, color);
                    }
                }
            }
        }
    }

    for index in 0..=SIZE {
        let thickness = if index % 3 == 0 { 3.0 } else { 1.0 };
        let color = if index % 3 == 0 { INK } else { Color::new(0.68, 0.72, 0.77, 1.0) };
        let offset = index as f32 * CELL;
        draw_line(BOARD_X + offset, BOARD_Y, BOARD_X + offset, BOARD_Y + BOARD_SIZE, thickness, color);
        draw_line(BOARD_X, BOARD_Y + offset, BOARD_X + BOARD_SIZE, BOARD_Y + offset, thickness, color);
    }
}

fn draw_panel(game: &Game) {
    draw_text("NUMBERS", PANEL_X + 19.0, 125.0, 20.0, MUTED);
    let origin = vec2(PANEL_X + 19.0, 172.0);
    for number in 1..=9 {
        let index = number - 1;
        let center = vec2(origin.x + (index % 3) as f32 * 67.0, origin.y + (index / 3) as f32 * 67.0);
        let complete = game.number_complete(number);
        let active = game.highlight_mode && game.highlighted_number == Some(number);
        let fill = if complete {
            Color::new(0.86, 0.93, 0.88, 1.0)
        } else if active {
            Color::new(0.78, 0.82, 0.88, 1.0)
        } else {
            WHITE
        };
        draw_circle(center.x, center.y, 25.0, fill);
        draw_circle_lines(
            center.x,
            center.y,
            25.0,
            if active { 3.0 } else { 1.5 },
            if active {
                BLUE
            } else {
                Color::new(0.73, 0.77, 0.82, 1.0)
            },
        );
        let text = number.to_string();
        let dimensions = measure_text(&text, None, 27, 1.0);
        draw_text(
            &text,
            center.x - dimensions.width / 2.0,
            center.y - dimensions.height / 2.0 + dimensions.offset_y,
            27.0,
            if complete { MUTED } else { INK },
        );
    }

    let pencil = pencil_button();
    let pencil_hovered = pencil.contains(vec2(mouse_position().0, mouse_position().1));
    let pencil_fill = if pencil_hovered {
        Color::new(0.78, 0.82, 0.88, 1.0)
    } else if game.pencil_mode {
        PALE_BLUE
    } else {
        WHITE
    };
    draw_rectangle(pencil.x, pencil.y, pencil.w, pencil.h, pencil_fill);
    draw_rectangle_lines(
        pencil.x,
        pencil.y,
        pencil.w,
        pencil.h,
        1.5,
        if game.pencil_mode { BLUE } else { MUTED },
    );
    draw_centered_text(
        if game.pencil_mode {
            "Pencil mode  [Space]"
        } else {
            "Pen mode  [Space]"
        },
        pencil,
        19.0,
        INK,
    );

    let elapsed = game.elapsed();
    let minutes = elapsed / 60;
    let seconds = elapsed % 60;
    draw_text("SESSION", PANEL_X + 10.0, 500.0, 18.0, MUTED);
    draw_text(format!("Time       {minutes:02}:{seconds:02}"), PANEL_X + 10.0, 535.0, 21.0, INK);
    draw_text(format!("Mistakes   {}", game.mistakes), PANEL_X + 10.0, 568.0, 21.0, INK);
    draw_text(format!("Hints      {}", game.hints), PANEL_X + 10.0, 601.0, 21.0, INK);

    draw_text("HOW TO PLAY", PANEL_X + 10.0, 655.0, 18.0, MUTED);
    draw_text("Click a cell; press 1–9 to enter.", PANEL_X + 10.0, 680.0, 15.0, MUTED);
    draw_text("Click number to highlight • Shift toggle", PANEL_X + 10.0, 702.0, 15.0, MUTED);
    draw_text("Ctrl+1–9 highlight • Q clear peer notes", PANEL_X + 10.0, 724.0, 15.0, MUTED);
    draw_text("Arrows/WASD move • Space pencil", PANEL_X + 10.0, 746.0, 15.0, MUTED);
    draw_text("H hint • C check • N new • R reset • Del clear", PANEL_X + 10.0, 768.0, 15.0, MUTED);
}

fn draw_buttons(_game: &Game) {
    let buttons = [
        ("New", Action::New),
        ("Check", Action::Check),
        ("Hint", Action::Hint),
        ("Reset", Action::Reset),
        ("Solve", Action::Solve),
    ];
    for (label, action) in buttons {
        let rect = button_at_action(action);
        let hovered = rect.contains(vec2(mouse_position().0, mouse_position().1));
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, if hovered { PALE_BLUE } else { WHITE });
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, Color::new(0.66, 0.71, 0.77, 1.0));
        draw_centered_text(label, rect, 19.0, INK);
    }
}

fn button_at_action(action: Action) -> Rect {
    let offset = match action {
        Action::New => 0.0,
        Action::Check => 112.0,
        Action::Hint => 224.0,
        Action::Reset => 336.0,
        Action::Solve => 448.0,
    };
    Rect::new(BOARD_X + offset, 690.0, 104.0, 42.0)
}

fn draw_centered_text(label: &str, rect: Rect, font_size: f32, color: Color) {
    let dimensions = measure_text(label, None, font_size as u16, 1.0);
    draw_text(label, rect.x + (rect.w - dimensions.width) / 2.0, rect.y + (rect.h + dimensions.height) / 2.0 - 2.0, font_size, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_game() -> Game {
        let puzzle = Puzzle {
            board: [[0; SIZE]; SIZE],
            solution: generate_puzzle().solution,
        };
        Game {
            board: [[0; SIZE]; SIZE],
            puzzle,
            pencil_marks: [[0; SIZE]; SIZE],
            selected: None,
            highlight_mode: false,
            highlighted_number: None,
            pencil_mode: false,
            mistakes: 0,
            hints: 0,
            status: String::new(),
            started_at: 0.0,
            finished_at: None,
            solved: false,
            next_puzzle: None,
            generation_receiver: None,
            pending_new_game: false,
        }
    }

    #[test]
    fn number_highlighting_can_be_selected_and_toggled_off() {
        let mut game = test_game();
        let number = game.puzzle.solution[0][0];
        game.board[0][0] = number;
        game.selected = Some((0, 0));

        game.toggle_number_highlight();
        assert!(game.highlight_mode);
        assert_eq!(game.highlighted_number, Some(number));

        game.toggle_number_highlight();
        assert!(!game.highlight_mode);
        assert_eq!(game.highlighted_number, None);

        game.select_highlight_number(number);
        assert!(game.highlight_mode);
        assert_eq!(game.highlighted_number, Some(number));
    }

    #[test]
    fn completed_number_requires_all_nine_correct_placements() {
        let mut game = test_game();
        let number = game.puzzle.solution[0][0];
        let cells: Vec<_> = (0..SIZE)
            .flat_map(|row| (0..SIZE).map(move |col| (row, col)))
            .filter(|&(row, col)| game.puzzle.solution[row][col] == number)
            .collect();

        for &(row, col) in cells.iter().take(8) {
            game.board[row][col] = number;
        }
        assert!(!game.number_complete(number));

        let (row, col) = cells[8];
        game.board[row][col] = number;
        assert!(game.number_complete(number));
    }

    #[test]
    fn peer_note_cleanup_removes_the_selected_digit_from_row_column_and_box() {
        let mut game = test_game();
        let selected = (4, 4);
        let bit = 1 << 5;
        game.selected = Some(selected);
        game.board[selected.0][selected.1] = 5;
        for (row, col) in [(4, 3), (3, 4), (3, 3), (0, 0)] {
            game.pencil_marks[row][col] = bit;
        }

        game.clear_peer_pencil_marks();

        for (row, col) in [(4, 3), (3, 4), (3, 3)] {
            assert_eq!(game.pencil_marks[row][col] & bit, 0);
        }
        assert_eq!(game.pencil_marks[0][0] & bit, bit);
    }

    #[test]
    fn entering_the_same_wrong_value_twice_counts_one_mistake() {
        let mut game = test_game();
        let correct = game.puzzle.solution[0][0];
        let wrong = correct % 9 + 1;
        game.selected = Some((0, 0));

        game.enter_number(wrong);
        game.enter_number(wrong);

        assert_eq!(game.mistakes, 1);
        assert_eq!(game.board[0][0], wrong);
    }
}
