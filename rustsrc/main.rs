mod game;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use game::{Card, CardColor, Game, Shading, Shape};

const STARTING_CARDS: usize = 12;
const EXTRA_CARDS: usize = 3;
const MAX_GIVE_UPS: usize = 3;
const MAX_HINTS: usize = 7;

struct SetApp {
    game: Game,
    cards: Vec<Card>,
    selected: Vec<usize>,
    hint: Option<[usize; 3]>,
    hints_used: usize,
    give_ups_used: usize,
    played: usize,
    result: Option<bool>,
    help_open: bool,
    hint_started: f64,
    game_over: bool,
}

impl Default for SetApp {
    fn default() -> Self {
        let mut game = Game::default();
        let cards = game.reset();
        Self {
            game,
            cards,
            selected: Vec::new(),
            hint: None,
            hints_used: 0,
            give_ups_used: 0,
            played: 0,
            result: None,
            help_open: false,
            hint_started: 0.0,
            game_over: false,
        }
    }
}

impl SetApp {
    fn select(&mut self, index: usize) {
        if self.result.is_some() || self.game_over {
            return;
        }
        self.hint = None;
        if let Some(position) = self.selected.iter().position(|&i| i == index) {
            self.selected.remove(position);
            return;
        }
        if self.selected.len() < 3 {
            self.selected.push(index);
        }
        if self.selected.len() == 3 {
            let chosen = [
                self.cards[self.selected[0]],
                self.cards[self.selected[1]],
                self.cards[self.selected[2]],
            ];
            self.result = Some(self.game.check_selection(chosen));
            self.played += 1;
        }
    }

    fn continue_round(&mut self) {
        let mut remove = self.selected.clone();
        remove.sort_unstable_by(|a, b| b.cmp(a));
        for index in remove {
            self.cards.remove(index);
        }
        if self.cards.len() < STARTING_CARDS {
            let needed = STARTING_CARDS - self.cards.len();
            self.cards.extend(self.game.draw(needed));
        }
        self.selected.clear();
        self.result = None;
        self.hint = None;
        if self.cards.len() < 3 && self.game.cards_remaining() == 0 {
            self.game_over = true;
        }
    }

    fn give_up(&mut self) {
        if self.give_ups_used >= MAX_GIVE_UPS || self.result.is_some() {
            return;
        }
        let extra = self.game.draw(EXTRA_CARDS);
        if !extra.is_empty() {
            self.cards.extend(extra);
            self.give_ups_used += 1;
            self.hint = None;
        }
    }

    fn draw_card(
        ui: &mut egui::Ui,
        card: Card,
        selected: bool,
        highlighted: bool,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(88.0, 116.0), Sense::click());
        let background = if selected {
            Color32::from_rgb(190, 220, 250)
        } else if highlighted {
            Color32::from_rgb(255, 225, 120)
        } else {
            Color32::WHITE
        };
        ui.painter().rect(
            rect,
            5.0,
            background,
            Stroke::new(1.0_f32, Color32::DARK_GRAY),
            StrokeKind::Inside,
        );

        let color = match card.color {
            CardColor::Red => Color32::from_rgb(210, 35, 45),
            CardColor::Green => Color32::from_rgb(20, 145, 75),
            CardColor::Blue => Color32::from_rgb(40, 90, 205),
        };
        let total_height = 27.0 * f32::from(card.number) + 7.0 * f32::from(card.number - 1);
        let start_y = rect.center().y - total_height / 2.0;
        for n in 0..card.number {
            let cy = start_y + f32::from(n) * 34.0 + 13.5;
            let shape_rect =
                Rect::from_center_size(Pos2::new(rect.center().x, cy), Vec2::new(35.0, 27.0));
            let fill = if card.shading == Shading::Filled {
                color
            } else {
                Color32::WHITE
            };
            let stroke = Stroke::new(2.0_f32, color);
            match card.shape {
                Shape::Circle => {
                    ui.painter().circle(shape_rect.center(), 13.0, fill, stroke);
                    if card.shading == Shading::Striped {
                        for dx in [-8.0, -4.0, 0.0, 4.0, 8.0] {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(shape_rect.center().x + dx, cy - 8.0),
                                    Pos2::new(shape_rect.center().x + dx, cy + 8.0),
                                ],
                                Stroke::new(1.0_f32, color),
                            );
                        }
                    }
                }
                Shape::Square => {
                    ui.painter()
                        .rect(shape_rect, 0.0, fill, stroke, StrokeKind::Inside);
                    if card.shading == Shading::Striped {
                        for dx in [-10.0, -5.0, 0.0, 5.0, 10.0] {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(shape_rect.center().x + dx, cy - 10.0),
                                    Pos2::new(shape_rect.center().x + dx, cy + 10.0),
                                ],
                                Stroke::new(1.0_f32, color),
                            );
                        }
                    }
                }
                Shape::Triangle => {
                    let points = vec![
                        Pos2::new(shape_rect.center().x, cy - 13.0),
                        Pos2::new(shape_rect.center().x - 16.0, cy + 13.0),
                        Pos2::new(shape_rect.center().x + 16.0, cy + 13.0),
                    ];
                    ui.painter()
                        .add(egui::Shape::convex_polygon(points.clone(), fill, stroke));
                    if card.shading == Shading::Striped {
                        for dy in [-5.0, 1.0, 7.0] {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(shape_rect.center().x - 7.0, cy + dy),
                                    Pos2::new(shape_rect.center().x + 7.0, cy + dy),
                                ],
                                Stroke::new(1.0_f32, color),
                            );
                        }
                    }
                }
            }
        }
        response
    }
}

impl eframe::App for SetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hint.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(400));
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("SET Card Game");
            ui.horizontal(|ui| {
                ui.label(format!("Score: {}", self.game.score));
                ui.label(format!("Played: {}", self.played));
                ui.label(format!("Cards in deck: {}", self.game.cards_remaining()));
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.button("Help").clicked() {
                    self.help_open = true;
                }
                let give_up_enabled = self.give_ups_used < MAX_GIVE_UPS && self.game.cards_remaining() > 0 && self.result.is_none();
                if ui.add_enabled(give_up_enabled, egui::Button::new(format!("Give Up ({} left)", MAX_GIVE_UPS - self.give_ups_used))).clicked() { self.give_up(); }
                let hint_enabled = self.hints_used < MAX_HINTS && self.selected.is_empty() && self.hint.is_none() && self.result.is_none();
                if ui.add_enabled(hint_enabled, egui::Button::new(format!("Hint ({} left)", MAX_HINTS - self.hints_used))).clicked() {
                    if let Some(found) = Game::find_hint(&self.cards) {
                        self.hint = Some(found);
                        self.hints_used += 1;
                        self.hint_started = ctx.input(|i| i.time);
                    } else {
                        ui.label("No SET found. Use Give Up to add cards, if available.");
                    }
                }
                if ui.button("New Game").clicked() {
                    self.cards = self.game.reset(); self.selected.clear(); self.hint = None;
                    self.hints_used = 0; self.give_ups_used = 0; self.played = 0;
                    self.result = None; self.game_over = false;
                }
            });
            ui.separator();

            if self.hint.is_some() && ctx.input(|i| i.time) - self.hint_started > 5.0 { self.hint = None; }
            let flash = self.hint.is_some() && ((ctx.input(|i| i.time) * 2.5) as i64) % 2 == 0;
            let mut clicked = None;
            let columns = self.cards.len().div_ceil(3);
            egui::Grid::new("card_grid").spacing(Vec2::new(8.0, 8.0)).show(ui, |ui| {
                for index in 0..self.cards.len() {
                    let highlighted = flash && self.hint.map_or(false, |set| set.contains(&index));
                    let response = Self::draw_card(ui, self.cards[index], self.selected.contains(&index), highlighted);
                    if response.clicked() { clicked = Some(index); }
                    if index % columns == columns - 1 { ui.end_row(); }
                }
            });
            if let Some(index) = clicked { self.select(index); }

            if self.game_over {
                ui.separator();
                ui.heading("Game over");
                ui.label(format!("Final score: {} — rounds played: {}", self.game.score, self.played));
            }
            ui.add_space(8.0);
            ui.small("A SET has three cards whose shape, color, number, and shading are each all the same or all different.");
        });

        if self.help_open {
            egui::Window::new("Help - SET Rules")
                .collapsible(false)
                .resizable(false)
                .open(&mut self.help_open)
                .show(ctx, |ui| {
                    ui.heading("How to play");
                    ui.label("Click cards to select up to three. Click a selected card again to unselect it. After three selections, the game checks your SET.");
                    ui.add_space(8.0);
                    ui.heading("SET rules");
                    ui.label("Each property must be either all the same across the three cards, or all different.");
                    ui.label("Properties: shape (circle, triangle, square), color (red, green, blue), number (1, 2, 3), and shading (outline, striped, filled).");
                    ui.add_space(8.0);
                    ui.label("Scoring: +1 for a valid SET; -1 for an invalid selection.");
                    ui.label("Give Up adds three cards when available (up to three times). Hints highlight a valid SET (up to seven times).");
                });
        }

        if let Some(valid) = self.result {
            egui::Window::new("Game Result")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.colored_label(
                        if valid {
                            Color32::DARK_GREEN
                        } else {
                            Color32::DARK_RED
                        },
                        if valid {
                            "You Win! Valid SET."
                        } else {
                            "You Lose! Not a valid SET."
                        },
                    );
                    ui.label(format!("Score: {}", self.game.score));
                    if ui.button("Continue").clicked() {
                        self.continue_round();
                    }
                });
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "SET Card Game",
        options,
        Box::new(|_creation_context| Ok(Box::new(SetApp::default()))),
    )
}
