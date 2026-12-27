//! Converter tab: Favorites row, all-tools grid with long-press favoriting.

use super::{fav_pill, hscroll, section_label, tap, top_switcher, RustlyApp, Screen, Tap, ToolId};
use crate::theme::{self, icons, Palette};
use eframe::egui::{self, Align2, Response, Sense, Ui, Vec2};

fn tile(
    ui: &mut Ui,
    pal: &Palette,
    width: f32,
    height: f32,
    tool: ToolId,
    is_fav: bool,
) -> (Response, Tap) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let t = tap(ui, &resp, 0.5);
    let bg = if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        theme::mix(pal.card, pal.key, 0.55)
    } else {
        pal.card
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 20.0, bg);
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 33.0),
        Align2::CENTER_CENTER,
        tool.icon(),
        theme::font_icon(26.0),
        pal.text,
    );
    let galley = painter.layout(
        tool.grid_label().to_string(),
        theme::font_body(12.5),
        pal.text,
        width - 12.0,
    );
    let size = galley.size();
    let top = rect.top() + 53.0;
    painter.galley(
        egui::pos2(rect.center().x - size.x / 2.0, top),
        galley,
        pal.text,
    );
    if is_fav {
        painter.text(
            egui::pos2(rect.right() - 15.0, rect.top() + 15.0),
            Align2::CENTER_CENTER,
            icons::STAR,
            theme::font_icon(12.0),
            pal.accent,
        );
    }
    (resp, t)
}

pub fn converter_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if let Some(target) = top_switcher(ui, pal, Screen::Converter) {
        match target {
            Screen::Settings => app.push_screen(Screen::Settings, ui.ctx()),
            tab => app.go_tab(tab),
        }
    }

    let mut open: Option<ToolId> = None;
    let mut toggle_fav: Option<ToolId> = None;

    egui::ScrollArea::vertical()
        .id_salt("converter_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(2.0);
            section_label(ui, pal, "FAVORITES");
            ui.add_space(2.0);

            let favorites: Vec<ToolId> = app
                .state
                .favorites
                .iter()
                .filter_map(|id| ToolId::from_id(id))
                .collect();
            if favorites.is_empty() {
                ui.label(
                    egui::RichText::new("Long-press any tool below to pin it here.")
                        .font(theme::font_body(12.5))
                        .color(pal.muted),
                );
                ui.add_space(4.0);
            } else {
                hscroll(ui, "favorites_row", |ui| {
                    for tool in favorites {
                        let resp = fav_pill(ui, pal, tool.icon(), tool.short_label());
                        let t = tap(ui, &resp, 0.5);
                        if t.clicked {
                            open = Some(tool);
                        } else if t.long {
                            toggle_fav = Some(tool);
                        }
                    }
                });
            }

            ui.add_space(10.0);
            section_label(ui, pal, "ALL TOOLS");
            ui.add_space(4.0);

            let gap = 10.0;
            let avail = ui.available_width();
            let tile_w = ((avail - gap * 2.0) / 3.0).floor().max(60.0);
            let tile_h = 94.0;
            let all = ToolId::ALL;
            for chunk in all.chunks(3) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for tool in chunk {
                        let is_fav = app.state.is_favorite(tool.id());
                        let (resp, t) = tile(ui, pal, tile_w, tile_h, *tool, is_fav);
                        if t.clicked || (resp.clicked() && !t.long) {
                            open = Some(*tool);
                        } else if t.long {
                            toggle_fav = Some(*tool);
                        }
                    }
                });
                ui.add_space(gap);
            }
            ui.add_space(2.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Tap to open · long-press to add to Favorites")
                        .font(theme::font_body(11.5))
                        .color(pal.muted),
                );
            });
            ui.add_space(14.0);
        });

    if let Some(tool) = open {
        app.buzz_light();
        app.open_tool(tool, ui.ctx());
    } else if let Some(tool) = toggle_fav {
        app.toggle_favorite(tool, ui);
    }
}
