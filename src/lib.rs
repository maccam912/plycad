use egui::{Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};

pub struct PlycadApp {
    view: ViewMode,
    debug: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Sketch,
    Layout,
    Mate,
    Preview,
    Export,
}

impl ViewMode {
    const ALL: [Self; 5] = [
        Self::Sketch,
        Self::Layout,
        Self::Mate,
        Self::Preview,
        Self::Export,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Sketch => "Sketch",
            Self::Layout => "Layout",
            Self::Mate => "Mate",
            Self::Preview => "Preview",
            Self::Export => "Export",
        }
    }
}

impl PlycadApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

impl Default for PlycadApp {
    fn default() -> Self {
        Self {
            view: ViewMode::Sketch,
            debug: false,
        }
    }
}

impl eframe::App for PlycadApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("menu_bar").show_inside(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New").clicked() {
                        self.reset();
                        ui.close();
                    }

                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button("Exit").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Edit", |_ui| {});
                ui.menu_button("View", |ui| {
                    for view in ViewMode::ALL {
                        if ui
                            .selectable_value(&mut self.view, view, view.label())
                            .clicked()
                        {
                            ui.close();
                        }
                    }
                });
                ui.menu_button("Help", |ui| {
                    ui.checkbox(&mut self.debug, "Debug");
                });
            });
        });

        if self.debug {
            egui::Panel::bottom("debug_panel")
                .resizable(true)
                .default_size(140.0)
                .show_inside(ui, |ui| {
                    self.show_debug_panel(ui);
                });
        }

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let available = ui.available_size();
            let (rect, _response) = ui.allocate_exact_size(available, egui::Sense::drag());
            draw_workspace(ui, rect);
        });
    }
}

impl PlycadApp {
    fn show_debug_panel(&self, ui: &mut egui::Ui) {
        ui.heading("Debug");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::CollapsingHeader::new("PlycadApp")
                .default_open(true)
                .show(ui, |ui| {
                    debug_state_row(ui, "view", self.view.label());
                    debug_state_row(ui, "debug", self.debug.to_string());
                });
        });
    }
}

fn debug_state_row(ui: &mut egui::Ui, name: &str, value: impl std::fmt::Display) {
    ui.horizontal(|ui| {
        ui.monospace(name);
        ui.label("=");
        ui.monospace(value.to_string());
    });
}

fn draw_workspace(ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_rgb(24, 27, 31));

    let minor = Stroke::new(1.0, Color32::from_rgb(42, 47, 54));
    let major = Stroke::new(1.0, Color32::from_rgb(58, 65, 74));
    let spacing = 24.0;
    let origin = rect.center();

    let mut x = origin.x;
    while x <= rect.right() {
        let offset = ((x - origin.x) / spacing).round() as i32;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            if offset % 5 == 0 { major } else { minor },
        );
        x += spacing;
    }

    x = origin.x - spacing;
    while x >= rect.left() {
        let offset = ((x - origin.x) / spacing).round() as i32;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            if offset % 5 == 0 { major } else { minor },
        );
        x -= spacing;
    }

    let mut y = origin.y;
    while y <= rect.bottom() {
        let offset = ((y - origin.y) / spacing).round() as i32;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            if offset % 5 == 0 { major } else { minor },
        );
        y += spacing;
    }

    y = origin.y - spacing;
    while y >= rect.top() {
        let offset = ((y - origin.y) / spacing).round() as i32;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            if offset % 5 == 0 { major } else { minor },
        );
        y -= spacing;
    }

    painter.line_segment(
        [
            Pos2::new(rect.left(), origin.y),
            Pos2::new(rect.right(), origin.y),
        ],
        Stroke::new(2.0, Color32::from_rgb(127, 161, 195)),
    );
    painter.line_segment(
        [
            Pos2::new(origin.x, rect.top()),
            Pos2::new(origin.x, rect.bottom()),
        ],
        Stroke::new(2.0, Color32::from_rgb(195, 127, 127)),
    );

    let sample = Rect::from_center_size(origin, Vec2::new(180.0, 110.0));
    painter.rect_stroke(
        sample,
        0.0,
        Stroke::new(2.0, Color32::from_rgb(210, 220, 230)),
        StrokeKind::Inside,
    );
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::wasm_bindgen;

    use crate::PlycadApp;

    #[wasm_bindgen(start)]
    pub fn start() {
        console_error_panic_hook::set_once();

        wasm_bindgen_futures::spawn_local(async {
            let canvas = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id("plycad_canvas"))
                .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
                .expect("failed to find canvas element");

            let result = eframe::WebRunner::new()
                .start(
                    canvas,
                    eframe::WebOptions::default(),
                    Box::new(|cc| Ok(Box::new(PlycadApp::new(cc)))),
                )
                .await;

            if let Err(error) = result {
                panic!("failed to start PlyCAD: {error:?}");
            }
        });
    }
}
