use egui::{Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::model::{AppModel, ViewMode};

pub(crate) enum MenuAction {
    New,
    Load,
    Save,
    #[cfg(not(target_arch = "wasm32"))]
    Exit,
}

pub(crate) fn show_menu_bar(ui: &mut egui::Ui, model: &mut AppModel) -> Option<MenuAction> {
    let mut action = None;

    egui::Panel::top("menu_bar").show_inside(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New").clicked() {
                    action = Some(MenuAction::New);
                    ui.close();
                }

                if ui.button("Load").clicked() {
                    action = Some(MenuAction::Load);
                    ui.close();
                }

                if ui.button("Save").clicked() {
                    action = Some(MenuAction::Save);
                    ui.close();
                }

                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Exit").clicked() {
                    action = Some(MenuAction::Exit);
                    ui.close();
                }
            });
            ui.menu_button("Edit", |_ui| {});
            ui.menu_button("View", |ui| {
                for view in ViewMode::ALL {
                    if ui
                        .selectable_value(&mut model.view, view, view.label())
                        .clicked()
                    {
                        ui.close();
                    }
                }
            });
            ui.menu_button("Help", |ui| {
                ui.checkbox(&mut model.debug, "Debug");
            });
        });
    });

    action
}

pub(crate) fn show_debug_panel(ui: &mut egui::Ui, model: &AppModel) {
    ui.heading("Debug");
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::CollapsingHeader::new("PlycadApp")
            .default_open(true)
            .show(ui, |ui| {
                debug_state_row(ui, "view", model.view.label());
                debug_state_row(ui, "debug", model.debug.to_string());
            });
    });
}

fn debug_state_row(ui: &mut egui::Ui, name: &str, value: impl std::fmt::Display) {
    ui.horizontal(|ui| {
        ui.monospace(name);
        ui.label("=");
        ui.monospace(value.to_string());
    });
}

pub(crate) fn draw_workspace(ui: &egui::Ui, rect: Rect) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run_ui_test(content: impl FnMut(&mut egui::Ui)) {
        let ctx = egui::Context::default();
        let _ = ctx.run_ui(egui::RawInput::default(), content);
    }

    #[test]
    fn menu_bar_renders_without_action_when_nothing_is_clicked() {
        let mut model = AppModel::default();

        run_ui_test(|ui| {
            let action = show_menu_bar(ui, &mut model);

            assert!(action.is_none());
        });

        assert_eq!(model.view, ViewMode::Sketch);
        assert!(!model.debug);
    }

    #[test]
    fn debug_panel_renders_current_model_state() {
        let model = AppModel {
            view: ViewMode::Export,
            debug: true,
        };

        run_ui_test(|ui| {
            show_debug_panel(ui, &model);
        });
    }

    #[test]
    fn workspace_renders_for_a_non_empty_rect() {
        run_ui_test(|ui| {
            draw_workspace(
                ui,
                Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(320.0, 240.0)),
            );
        });
    }
}
