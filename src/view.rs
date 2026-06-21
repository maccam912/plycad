use egui::{Color32, Key, KeyboardShortcut, Modifiers, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::model::{AppModel, ViewMode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AppAction {
    New,
    Load,
    Save,
    #[cfg(not(target_arch = "wasm32"))]
    Exit,
}

impl AppAction {
    const FILE_ACTIONS: &'static [Self] = &[
        Self::New,
        Self::Load,
        Self::Save,
        #[cfg(not(target_arch = "wasm32"))]
        Self::Exit,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Load => "Load",
            Self::Save => "Save",
            #[cfg(not(target_arch = "wasm32"))]
            Self::Exit => "Exit",
        }
    }

    fn primary_shortcut(self) -> Option<KeyboardShortcut> {
        let command = Modifiers::COMMAND;

        match self {
            Self::New => Some(KeyboardShortcut::new(command, Key::N)),
            Self::Load => Some(KeyboardShortcut::new(command, Key::O)),
            Self::Save => Some(KeyboardShortcut::new(command, Key::S)),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Exit => Some(KeyboardShortcut::new(command, Key::Q)),
        }
    }
}

pub(crate) fn shortcut_action(ctx: &egui::Context) -> Option<AppAction> {
    ctx.input_mut(|input| {
        for action in AppAction::FILE_ACTIONS {
            let Some(shortcut) = action.primary_shortcut() else {
                continue;
            };

            if input.consume_shortcut(&shortcut) {
                return Some(*action);
            }
        }

        None
    })
}

pub(crate) fn show_menu_bar(ui: &mut egui::Ui, model: &mut AppModel) -> Option<AppAction> {
    let mut action = None;

    egui::Panel::top("menu_bar").show_inside(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                for file_action in AppAction::FILE_ACTIONS {
                    if action_button(ui, *file_action) {
                        action = Some(*file_action);
                        ui.close();
                    }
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

fn action_button(ui: &mut egui::Ui, action: AppAction) -> bool {
    let mut button = egui::Button::new(action.label());

    if let Some(shortcut) = action.primary_shortcut() {
        button = button.shortcut_text(ui.ctx().format_shortcut(&shortcut));
    }

    ui.add(button).clicked()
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
    fn file_actions_have_common_keyboard_shortcuts() {
        assert_eq!(
            AppAction::New.primary_shortcut(),
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::N))
        );
        assert_eq!(
            AppAction::Load.primary_shortcut(),
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::O))
        );
        assert_eq!(
            AppAction::Save.primary_shortcut(),
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::S))
        );

        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(
            AppAction::Exit.primary_shortcut(),
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::Q))
        );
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
