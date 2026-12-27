//! Settings: theme, accent (presets + custom RGB), haptics, number grouping.

use super::{card, header, section_label, RustlyApp};
use crate::platform::Haptic;
use crate::theme::{self, icons, Palette, ACCENT_PRESETS};
use eframe::egui::{self, Align, Align2, Layout, Margin, Response, Sense, Ui, Vec2};

fn theme_segment(ui: &mut Ui, pal: &Palette, label: &str, icon: &str, active: bool) -> Response {
    let font = theme::font_body(12.5);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(72.0, 32.0), Sense::click());
    let (bg, fg) = if active {
        (pal.accent, pal.on_accent)
    } else {
        (egui::Color32::TRANSPARENT, pal.muted)
    };
    ui.painter().rect_filled(rect, 16.0, bg);
    let iw = 16.0;
    let tw = super::text_w(ui, label, &font);
    let total = iw + 5.0 + tw;
    let left = rect.center().x - total / 2.0;
    ui.painter().text(
        egui::pos2(left + iw / 2.0, rect.center().y),
        Align2::CENTER_CENTER,
        icon,
        theme::font_icon(16.0),
        fg,
    );
    ui.painter().text(
        egui::pos2(left + iw + 5.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    resp
}

fn switch(ui: &mut Ui, pal: &Palette, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(52.0, 30.0), Sense::click());
    let bg = if on { pal.accent } else { pal.key };
    ui.painter().rect_filled(rect, 15.0, bg);
    let knob_x = if on { rect.right() - 15.0 } else { rect.left() + 15.0 };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 11.0, egui::Color32::WHITE);
    resp
}

fn setting_row(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    subtitle: &str,
    control: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.set_width((ui.available_width() - 64.0).max(80.0));
                ui.label(
                    egui::RichText::new(title)
                        .font(theme::font_display(15.0))
                        .color(pal.text),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(subtitle)
                            .font(theme::font_body(12.0))
                            .color(pal.muted),
                    )
                    .wrap(),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| control(ui))
                .inner
        })
        .inner
    })
}

pub fn settings_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header(ui, pal, "Settings", |_ui| {}) {
        app.buzz_light();
        app.back(ui.ctx());
        return;
    }

    let mut new_dark: Option<bool> = None;
    let mut new_accent: Option<[u8; 3]> = None;
    let mut toggle_haptics = false;
    let mut toggle_lakh = false;

    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // --- Brand card ---------------------------------------------------
            card(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    ui.painter().rect_filled(rect, 16.0, pal.accent);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        icons::CALCULATE,
                        theme::font_icon(30.0),
                        pal.on_accent,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(
                            egui::RichText::new("Rustly")
                                .font(theme::font_display(20.0))
                                .color(pal.text),
                        );
                        ui.label(
                            egui::RichText::new("Calculator & Converter · v1.0")
                                .font(theme::font_body(12.5))
                                .color(pal.muted),
                        );
                    });
                });
            });

            ui.add_space(6.0);
            section_label(ui, pal, "APPEARANCE");
            ui.add_space(2.0);

            // --- Theme toggle -------------------------------------------------
            setting_row(
                ui,
                pal,
                "Theme",
                "Dark or light surface",
                |ui| {
                    let mut clicked: Option<bool> = None;
                    egui::Frame::new()
                        .fill(pal.field)
                        .corner_radius(20.0)
                        .inner_margin(Margin::same(4))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if theme_segment(ui, pal, "Dark", icons::DARK_MODE, app.state.dark).clicked() {
                                clicked = Some(true);
                            }
                            if theme_segment(ui, pal, "Light", icons::LIGHT_MODE, !app.state.dark).clicked() {
                                clicked = Some(false);
                            }
                        });
                    if let Some(d) = clicked {
                        new_dark = Some(d);
                    }
                    // Return a response for the row closure's type only; clicks are
                    // captured through `new_dark`.
                    ui.interact(
                        ui.max_rect(),
                        ui.scope_id().with("theme_control_sink"),
                        Sense::hover(),
                    )
                },
            );
            ui.add_space(2.0);

            // --- Accent -------------------------------------------------------
            card(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Accent color")
                            .font(theme::font_display(15.0))
                            .color(pal.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(theme::accent_name(app.state.accent))
                                .font(theme::font_body(12.5))
                                .color(pal.accent),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for preset in &ACCENT_PRESETS {
                        let selected = app.state.accent == preset.rgb;
                        let color = egui::Color32::from_rgb(preset.rgb[0], preset.rgb[1], preset.rgb[2]);
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
                        let c = rect.center();
                        if selected {
                            ui.painter().circle_stroke(
                                c,
                                20.0,
                                egui::Stroke::new(2.0, pal.text),
                            );
                            ui.painter().circle_filled(c, 15.0, color);
                            ui.painter().text(
                                c,
                                Align2::CENTER_CENTER,
                                icons::DONE,
                                theme::font_icon(18.0),
                                theme::on_accent_for(preset.rgb),
                            );
                        } else {
                            let radius = if resp.hovered() { 17.0 } else { 16.0 };
                            ui.painter().circle_filled(c, radius, color);
                        }
                        if resp.clicked() && !selected {
                            new_accent = Some(preset.rgb);
                        }
                    }
                });

                ui.add_space(14.0);
                super::hline(ui, pal);
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Custom accent")
                        .font(theme::font_body(11.5))
                        .color(pal.muted),
                );
                ui.add_space(4.0);
                let mut r = i32::from(app.state.accent[0]);
                let mut g = i32::from(app.state.accent[1]);
                let mut b = i32::from(app.state.accent[2]);
                let mut changed = false;
                let slider_w = (ui.available_width() - 64.0).max(80.0);
                for (label, value) in [("R", &mut r), ("G", &mut g), ("B", &mut b)] {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(label)
                                .font(theme::font_mono(12.0))
                                .color(pal.muted),
                        );
                        let resp = ui.add_sized(
                            [slider_w, 22.0],
                            egui::Slider::new(value, 0..=255).show_value(false),
                        );
                        if resp.changed() {
                            changed = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{:>3}", value))
                                    .font(theme::font_mono(12.0))
                                    .color(pal.text),
                            );
                        });
                    });
                }
                if changed {
                    new_accent = Some([r as u8, g as u8, b as u8]);
                }
            });

            ui.add_space(6.0);
            section_label(ui, pal, "BEHAVIOR & FORMATTING");
            ui.add_space(2.0);

            let resp = setting_row(
                ui,
                pal,
                "Haptics",
                "Tactile vibration on keypad press",
                |ui| switch(ui, pal, app.state.haptics),
            );
            if resp.clicked() {
                toggle_haptics = true;
            }
            ui.add_space(2.0);

            let resp = setting_row(
                ui,
                pal,
                "Lakh / Crore format",
                "Group digits as 12,34,567",
                |ui| switch(ui, pal, app.state.lakh_crore),
            );
            if resp.clicked() {
                toggle_lakh = true;
            }

            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("Rustly v{} · Pure Rust · Works offline", env!("CARGO_PKG_VERSION")))
                        .font(theme::font_body(11.5))
                        .color(pal.muted),
                );
            });
            ui.add_space(16.0);
        });

    if let Some(dark) = new_dark {
        if dark != app.state.dark {
            app.buzz_light();
            app.state.dark = dark;
            app.set_theme();
            app.persist();
        }
    }
    if let Some(accent) = new_accent {
        if accent != app.state.accent {
            app.state.accent = accent;
            app.set_theme();
            app.persist();
        }
    }
    if toggle_haptics {
        app.state.haptics = !app.state.haptics;
        app.persist();
        if app.state.haptics {
            app.buzz(Haptic::Light);
        }
    }
    if toggle_lakh {
        app.buzz_light();
        app.state.lakh_crore = !app.state.lakh_crore;
        app.persist();
        app.toast_now(
            ui,
            if app.state.lakh_crore {
                "Lakh / Crore grouping on"
            } else {
                "International grouping on"
            },
            false,
        );
    }
}
