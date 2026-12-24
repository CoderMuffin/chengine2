use std::time::Duration;

use crate::driver::*;
use crate::game::*;

use eframe::egui;
use egui::CornerRadius;

pub struct WindowBoardDisplay {
    driver: BoardDriver,
    selected: Option<Square>,
    cpu_enabled: bool,
}

impl WindowBoardDisplay {
    pub fn new() -> eframe::Result {
        eframe::run_native(
            "chengine2",
            eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 540.0]),
                ..Default::default()
            },
            Box::new(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                Ok(Box::new(WindowBoardDisplay {
                    driver: BoardDriver::new(),
                    selected: None,
                    cpu_enabled: true,
                }))
            }),
        )
    }
}

impl eframe::App for WindowBoardDisplay {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::no_frame()
            .show(ui, |ui| {
                let available = ui.available_size();
                let board_size = available.x.min(available.y).max(160.0);
                let square_size = board_size / 8.0;
                let computer_result = self.driver.computer_driver.best();

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.reset_style();
                        let (board_rect, _) = ui.allocate_exact_size(
                            egui::vec2(board_size, board_size),
                            egui::Sense::hover(),
                        );
                        let painter = ui.painter_at(board_rect);

                        let light = egui::Color32::from_rgb(238, 214, 179);
                        let dark = egui::Color32::from_rgb(181, 136, 99);
                        let highlight = egui::Color32::from_rgba_unmultiplied(120, 200, 90, 140);
                        let computer_highlight =
                            egui::Color32::from_rgba_unmultiplied(200, 120, 200, 140);

                        for y in 0..8 {
                            for x in 0..8 {
                                let square: Square = (x, 7 - y).into();
                                let min = board_rect.min
                                    + egui::vec2(x as f32 * square_size, y as f32 * square_size);
                                let sq_rect = egui::Rect::from_min_size(
                                    min,
                                    egui::vec2(square_size, square_size),
                                );

                                let base_color = if (x + y) % 2 == 0 { light } else { dark };
                                painter.rect_filled(sq_rect, 0.0, base_color);

                                if computer_result.is_some_and(|result| {
                                    result.move_.from == square || result.move_.to == square
                                }) {
                                    painter.rect_filled(sq_rect, 0.0, computer_highlight);
                                }
                                if self.selected == Some(square) {
                                    painter.rect_filled(sq_rect, 0.0, highlight);
                                }

                                if let Some(piece) = self.driver.board.piece_at(square) {
                                    let padding = square_size * 0.2;
                                    let img_rect = sq_rect.shrink(padding);
                                    egui::Image::new(piece_image(&piece))
                                        .maintain_aspect_ratio(true)
                                        .shrink_to_fit()
                                        .paint_at(ui, img_rect);
                                }

                                let response = ui.interact(
                                    sq_rect,
                                    ui.scope_id().with(("sq", y, x)),
                                    egui::Sense::click(),
                                );

                                if response.clicked() {
                                    if let Some(from) = self.selected {
                                        self.driver.process(BoardDriverCommand::Move(Move::new(
                                            from, square,
                                        )));
                                        self.selected = None;
                                    } else if self
                                        .driver
                                        .board
                                        .is_color(square, self.driver.board.to_move)
                                    {
                                        self.selected = Some(square);
                                    }
                                }
                            }
                        }
                    });

                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.reset_style();

                        let black = egui::Color32::from_rgb(50, 50, 50);
                        let white = egui::Color32::from_rgb(210, 210, 210);
                        let gray = egui::Color32::from_rgb(127, 127, 127);

                        ui.heading("chengine2");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("New Game").clicked() {
                                self.selected = None;
                                self.driver.process(BoardDriverCommand::Reset);
                            }
                            if ui.button("Undo").clicked() {
                                self.selected = None;
                                self.driver.process(BoardDriverCommand::Undo);
                            }
                            if ui.button("CPU").clicked() {
                                if let Some(result) = self.driver.computer_driver.best() {
                                    self.driver.process(BoardDriverCommand::Move(result.move_));
                                }
                            }
                            if ui.button("Copy FEN").clicked() {
                                ui.ctx().copy_text(self.driver.board.fen());
                            }
                            if ui.checkbox(&mut self.cpu_enabled, "CPU").changed() {
                                self.driver.computer_driver.set_enabled(self.cpu_enabled);
                            }
                        });

                        let eval = self
                            .driver
                            .board
                            .to_move
                            .sign(computer_result.map_or(0, |r| r.eval))
                            as f32
                            / 100.0;
                        ui.label(computer_result.map_or("(cpu: ???)".into(), |result| {
                            format!("eval: {} (depth {})", eval, result.depth)
                        }));

                        let (rect, _response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width().max(1.0), 16.0),
                            egui::Sense::hover(),
                        );

                        let painter = ui.painter();
                        let share = 1.0 / (1.0 + (-0.5 * eval).exp());

                        painter.rect_filled(rect, 4, black);
                        let split_x = egui::lerp(rect.left()..=rect.right(), share);
                        let white_rect =
                            egui::Rect::from_min_max(rect.min, egui::pos2(split_x, rect.max.y));
                        painter.rect_filled(
                            white_rect,
                            CornerRadius {
                                nw: 4,
                                ne: 0,
                                se: 0,
                                sw: 4,
                            },
                            white,
                        );

                        painter.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            eval,
                            egui::FontId::proportional(12.0),
                            gray,
                        );
                    });

                    ui.request_repaint_after(Duration::from_millis(250));
                });
            });
    }
}

macro_rules! include_images {
    ($str:expr, [$($path:literal),* $(,)?]) => {
        match $str {
            $( $path => egui::include_image!($path), )*
            _ => "".into()
        }
    }
}

pub fn piece_image(p: &Piece) -> egui::ImageSource<'static> {
    include_images!(
        format!("../../assets/{}{}.png", p.color.char(), p.id).as_str(),
        [
            "../../assets/bb.png",
            "../../assets/bk.png",
            "../../assets/bn.png",
            "../../assets/bp.png",
            "../../assets/bq.png",
            "../../assets/br.png",
            "../../assets/wb.png",
            "../../assets/wk.png",
            "../../assets/wn.png",
            "../../assets/wp.png",
            "../../assets/wq.png",
            "../../assets/wr.png",
        ]
    )
}
