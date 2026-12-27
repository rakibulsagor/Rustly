//! Tool screens: cash counter, amount in words, zakat, step solver and
//! password entropy.

use super::{card, header, hline, icon_button, pill, star_button, RustlyApp, ToolId};
use crate::convert::{
    amount_in_words, cash_totals, crack_time_label, password_entropy_bits, password_strength,
    pop_digit, push_digit, solve_steps, zakat, DENOMINATIONS,
};
use crate::theme::{self, icons, Palette};
use eframe::egui::{
    self, Align, Align2, Frame, Layout, Margin, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
};

pub fn tool_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette, tool: ToolId) {
    match tool {
        ToolId::CashCounter => cash_counter_screen(app, ui, pal),
        ToolId::Words => words_screen(app, ui, pal),
        ToolId::Zakat => zakat_screen(app, ui, pal),
        ToolId::StepSolver => step_solver_screen(app, ui, pal),
        ToolId::PasswordEntropy => password_screen(app, ui, pal),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Shared tool helpers
// ---------------------------------------------------------------------------

/// Draws Back + title + star and handles the shared navigation.
/// Returns true when the caller should stop drawing this frame.
fn tool_chrome(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette, tool: ToolId) -> bool {
    super::units::header_star(app, ui, pal, tool)
}

/// Equal-width toggle segment (active = accent filled).
fn segment_half(ui: &mut Ui, pal: &Palette, label: &str, active: bool, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let bg = if active {
        pal.accent
    } else if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else {
        pal.card
    };
    let fg = if active { pal.on_accent } else { pal.muted };
    ui.painter().rect_filled(rect, 14.0, bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font_display(14.0),
        fg,
    );
    resp
}

/// Small 36–40px rounded key painted directly inside a fixed rect.
fn compact_key(
    ui: &mut Ui,
    pal: &Palette,
    rect: Rect,
    label: &str,
    id: egui::Id,
    accent: bool,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let bg = if accent {
        if resp.is_pointer_button_down_on() {
            pal.accent_pressed
        } else {
            pal.accent
        }
    } else if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else {
        pal.key
    };
    let fg = if accent { pal.on_accent } else { pal.text };
    ui.painter().rect_filled(rect, 10.0, bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font_display(19.0),
        fg,
    );
    resp
}

// ---------------------------------------------------------------------------
// Cash counter
// ---------------------------------------------------------------------------

fn cash_counter_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    let fav = app.state.is_favorite(ToolId::CashCounter.id());
    let mut reset = false;
    let mut star = false;
    let back = header(ui, pal, "Cash Counter", |ui| {
        if star_button(ui, pal, fav).clicked() {
            star = true;
        }
        if pill(ui, pal, "Reset", false).clicked() {
            reset = true;
        }
    });
    if star {
        app.toggle_favorite(ToolId::CashCounter, ui);
    }
    if back {
        app.buzz_light();
        app.back(ui.ctx());
        return;
    }
    if reset {
        app.cash.counts = [0; 10];
        app.buzz_light();
    }

    let footer_reserve = 94.0;
    let list_h = (ui.available_height() - footer_reserve).max(140.0);
    let mut changed = false;
    let counts = &mut app.cash.counts;

    egui::ScrollArea::vertical()
        .id_salt("cash_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for i in 0..DENOMINATIONS.len() {
                let denom = DENOMINATIONS[i];
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
                let painter = ui.painter().clone();
                painter.rect_filled(rect, f32::from(theme::RADIUS), pal.card);
                painter.text(
                    egui::pos2(rect.left() + 16.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    format!("{denom}"),
                    theme::font_display(19.0),
                    pal.accent,
                );

                // Right-aligned subtotal, then stepper controls to its left.
                let sub_right = rect.right() - 16.0;
                let subtotal = u64::from(denom) * u64::from(counts[i]);
                painter.text(
                    egui::pos2(sub_right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    format!("{subtotal}"),
                    theme::font_mono(14.0),
                    pal.text,
                );
                let plus_center = egui::pos2(sub_right - 84.0 - 8.0 - 18.0, rect.center().y);
                let plus_rect = Rect::from_center_size(plus_center, Vec2::splat(36.0));
                let count_center = egui::pos2(plus_rect.left() - 20.0, rect.center().y);
                let minus_center = egui::pos2(count_center.x - 20.0 - 18.0, rect.center().y);
                let minus_rect = Rect::from_center_size(minus_center, Vec2::splat(36.0));

                let minus = compact_key(
                    ui,
                    pal,
                    minus_rect,
                    "−",
                    ui.make_persistent_id(("cash_minus", i)),
                    false,
                );
                let plus = compact_key(
                    ui,
                    pal,
                    plus_rect,
                    "+",
                    ui.make_persistent_id(("cash_plus", i)),
                    false,
                );
                painter.text(
                    count_center,
                    Align2::CENTER_CENTER,
                    format!("{}", counts[i]),
                    theme::font_display(18.0),
                    pal.text,
                );

                if minus.clicked() {
                    counts[i] = counts[i].saturating_sub(1);
                    changed = true;
                }
                if plus.clicked() {
                    counts[i] = counts[i].saturating_add(1);
                    changed = true;
                }
            }
        });

    let (notes, total) = cash_totals(counts);
    if changed {
        app.buzz_light();
    }

    // Sticky footer card.
    let remaining = (ui.available_height() - 82.0).max(0.0);
    if remaining > 0.0 {
        ui.add_space(remaining);
    }
    let format_total = crate::convert::format_number(total as f64, app.state.lakh_crore);
    super::units::accent_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new("Total notes")
                        .font(theme::font_body(12.0))
                        .color(pal.muted),
                );
                ui.label(
                    RichText::new(format!("{notes}"))
                        .font(theme::font_display(20.0))
                        .color(pal.text),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("Grand total")
                            .font(theme::font_body(12.0))
                            .color(pal.accent),
                    );
                    ui.label(
                        RichText::new(format!("{format_total} BDT"))
                            .font(theme::font_display(23.0))
                            .color(pal.text),
                    );
                });
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Amount in Words
// ---------------------------------------------------------------------------

fn words_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if tool_chrome(app, ui, pal, ToolId::Words) {
        return;
    }
    let mut copy_req: Option<String> = None;
    let mut pressed = false;

    let form = &mut app.words;
    let gap = 8.0;
    let key_h = 50.0;
    let keypad_h = 4.0 * key_h + 3.0 * gap;
    let top_h = (ui.available_height() - keypad_h - 10.0).max(120.0);

    egui::ScrollArea::vertical()
        .id_salt("words_scroll")
        .max_height(top_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            super::units::accent_card(ui, pal, |ui| {
                ui.label(
                    RichText::new("AMOUNT")
                        .font(theme::font_body(11.0))
                        .color(pal.accent),
                );
                ui.add_space(2.0);
                super::field_full(ui, pal, &mut form.input, "0", theme::font_display(28.0));
            });
            ui.add_space(6.0);

            // Lakh/Crore vs International numbering toggle.
            let half = ((ui.available_width() - 8.0) / 2.0).floor();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if segment_half(ui, pal, "Lakh / Crore", form.lakh, half).clicked() {
                    form.lakh = true;
                    form.committed = false;
                }
                if segment_half(ui, pal, "International", !form.lakh, half).clicked() {
                    form.lakh = false;
                    form.committed = false;
                }
            });
            ui.add_space(6.0);

            let raw = crate::convert::parse_number(&form.input);
            let words = raw.map(|v| amount_in_words(v, form.lakh));
            card(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("In words")
                            .font(theme::font_body(11.5))
                            .color(pal.muted),
                    );
                    if let Some(text) = &words {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill(ui, pal, "Copy", false).clicked() {
                                copy_req = Some(text.clone());
                            }
                        });
                    }
                });
                ui.add_space(4.0);
                match &words {
                    Some(text) => {
                        ui.add(
                            egui::Label::new(
                                RichText::new(text)
                                    .font(theme::font_body(17.0))
                                    .color(pal.text),
                            )
                            .wrap(),
                        );
                        if form.committed {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("✓ Confirmed")
                                    .font(theme::font_body(12.0))
                                    .color(pal.accent),
                            );
                        }
                    }
                    None => {
                        ui.add(
                            egui::Label::new(
                                RichText::new("Enter an amount to see it in words.")
                                    .font(theme::font_body(14.0))
                                    .color(pal.muted),
                            )
                            .wrap(),
                        );
                    }
                }
            });
        });

    ui.add_space(4.0);

    // --- Keypad ------------------------------------------------------------
    let w = ui.available_width();
    let kw = ((w - 3.0 * gap) / 4.0).floor().max(40.0);
    let mut act: Option<&'static str> = None;
    ui.spacing_mut().item_spacing.y = 0.0;

    let mut row = |ui: &mut Ui, keys: [(&'static str, &'static str, super::KeyStyle); 4]| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, action, style) in keys {
                let fs = if style == super::KeyStyle::Num {
                    20.0
                } else {
                    17.0
                };
                if super::key(ui, pal, label, kw, key_h, style, fs).clicked() {
                    act = Some(action);
                }
            }
        });
    };
    row(
        ui,
        [
            ("7", "7", super::KeyStyle::Num),
            ("8", "8", super::KeyStyle::Num),
            ("9", "9", super::KeyStyle::Num),
            (icons::BACKSPACE, "back", super::KeyStyle::Func),
        ],
    );
    ui.add_space(gap);
    row(
        ui,
        [
            ("4", "4", super::KeyStyle::Num),
            ("5", "5", super::KeyStyle::Num),
            ("6", "6", super::KeyStyle::Num),
            ("AC", "clear", super::KeyStyle::Func),
        ],
    );
    ui.add_space(gap);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = gap;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (label, action) in [("1", "1"), ("2", "2"), ("3", "3")] {
                    if super::key(ui, pal, label, kw, key_h, super::KeyStyle::Num, 20.0).clicked() {
                        act = Some(action);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                let wide = kw * 2.0 + gap;
                if super::key(ui, pal, "0", wide, key_h, super::KeyStyle::Num, 20.0).clicked() {
                    act = Some("0");
                }
                if super::key(ui, pal, ".", kw, key_h, super::KeyStyle::Num, 20.0).clicked() {
                    act = Some(".");
                }
            });
        });
        let tall = key_h * 2.0 + gap;
        if super::key(
            ui,
            pal,
            icons::CHECK,
            kw.max(40.0),
            tall,
            super::KeyStyle::Op,
            24.0,
        )
        .clicked()
        {
            act = Some("ok");
        }
    });

    if let Some(action) = act {
        pressed = true;
        match action {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                if let Some(ch) = action.chars().next() {
                    push_digit(&mut form.input, ch);
                }
                form.committed = false;
            }
            "." => {
                push_digit(&mut form.input, '.');
                form.committed = false;
            }
            "back" => {
                pop_digit(&mut form.input);
                form.committed = false;
            }
            "clear" => {
                form.input.clear();
                form.committed = false;
            }
            "ok" => {
                let valid = crate::convert::parse_number(&form.input)
                    .map(|v| v.abs() < 1e12)
                    .unwrap_or(false);
                if valid {
                    form.committed = true;
                }
            }
            _ => {}
        }
    }

    if pressed {
        app.buzz_light();
    }
    if let Some(text) = copy_req {
        app.buzz_light();
        app.copy(ui, &text);
    }
}

// ---------------------------------------------------------------------------
// Zakat
// ---------------------------------------------------------------------------

fn stat_card(ui: &mut Ui, pal: &Palette, label: &str, buf: &mut String, width: f32, active: bool) {
    ui.allocate_ui_with_layout(Vec2::new(width, 82.0), Layout::top_down(Align::Min), |ui| {
        let frame = Frame::new()
            .fill(pal.card)
            .corner_radius(f32::from(theme::RADIUS))
            .inner_margin(Margin::symmetric(14, 12));
        let frame = if active {
            frame.stroke(Stroke::new(1.0, pal.accent))
        } else {
            frame
        };
        frame.show(ui, |ui| {
            ui.set_min_width(width - 28.0);
            ui.set_max_width(width - 28.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(label)
                    .font(theme::font_body(11.0))
                    .color(if active { pal.accent } else { pal.muted }),
            );
            ui.add(
                egui::TextEdit::singleline(buf)
                    .font(theme::font_display(19.0))
                    .text_color(pal.text)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .desired_width(width - 28.0),
            );
        });
    });
}

fn zakat_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if tool_chrome(app, ui, pal, ToolId::Zakat) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let form = &mut app.zakat;

    super::units::scroll_body(ui, "zakat_scroll", |ui| {
        let cash = crate::convert::parse_lenient(&form.cash);
        let gold = crate::convert::parse_lenient(&form.gold);
        let silver = crate::convert::parse_lenient(&form.silver);
        let business = crate::convert::parse_lenient(&form.business);
        let debts = crate::convert::parse_lenient(&form.debts);
        let nisab = crate::convert::parse_lenient(&form.nisab);
        let res = zakat(cash, gold, silver, business, debts, nisab);

        // --- Result card ---------------------------------------------------
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Zakat due (2.5%)")
                        .font(theme::font_body(12.0))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (label, emph) = if res.eligible {
                        ("Eligible", true)
                    } else {
                        ("Below nisab", false)
                    };
                    let _ = pill(ui, pal, label, emph);
                });
            });
            ui.add_space(2.0);
            // Must sit inside a horizontal row: a bare right-to-left layout in a
            // vertical parent claims all remaining height and hides the fields below.
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(crate::convert::format_number(res.due, lakh))
                                .font(theme::font_display(32.0))
                                .color(pal.accent),
                        )
                        .truncate(),
                    );
                });
            });
            ui.add_space(6.0);
            hline(ui, pal);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Net assets")
                        .font(theme::font_body(12.5))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} BDT",
                            crate::convert::format_number(res.net_assets, lakh)
                        ))
                        .font(theme::font_display(16.0))
                        .color(pal.text),
                    );
                });
            });
        });
        ui.add_space(8.0);

        // --- Editable inputs (2-column grid) --------------------------------
        let gap = 10.0;
        let w = ((ui.available_width() - gap) / 2.0).floor().max(80.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            stat_card(ui, pal, "CASH", &mut form.cash, w, true);
            stat_card(ui, pal, "GOLD", &mut form.gold, w, false);
        });
        ui.add_space(gap);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            stat_card(ui, pal, "SILVER", &mut form.silver, w, false);
            stat_card(ui, pal, "BUSINESS GOODS", &mut form.business, w, false);
        });
        ui.add_space(gap);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            stat_card(ui, pal, "DEBTS OWED", &mut form.debts, w, false);
            stat_card(ui, pal, "NISAB THRESHOLD", &mut form.nisab, w, false);
        });
        ui.add_space(8.0);

        if !res.eligible && res.nisab > 0.0 {
            let shortfall = (res.nisab - res.net_assets).max(0.0);
            super::units::hint_card(
                ui,
                pal,
                &format!(
                    "Net zakatable assets are {} BDT below the nisab threshold of {} BDT, so no zakat is due yet.",
                    crate::convert::format_number(shortfall, lakh),
                    crate::convert::format_number(res.nisab, lakh)
                ),
            );
        } else {
            super::units::hint_card(
                ui,
                pal,
                "Zakat is 2.5% of net zakatable assets held for one lunar year once they reach the nisab threshold. Adjust the nisab to the current gold or silver value.",
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Step solver
// ---------------------------------------------------------------------------

fn step_solver_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if tool_chrome(app, ui, pal, ToolId::StepSolver) {
        return;
    }
    let RustlyApp {
        state, steps: form, ..
    } = app;
    let lakh = state.lakh_crore;

    super::units::scroll_body(ui, "steps_scroll", |ui| {
        super::units::accent_card(ui, pal, |ui| {
            ui.label(
                RichText::new("EXPRESSION")
                    .font(theme::font_body(11.0))
                    .color(pal.accent),
            );
            ui.add_space(2.0);
            super::field_full(
                ui,
                pal,
                &mut form.input,
                "e.g. 12,450 × 1.18 + 320 ÷ 4",
                theme::font_display(22.0),
            );
        });
        ui.add_space(6.0);

        match solve_steps(&form.input, lakh) {
            Ok((steps, result)) => {
                if steps.is_empty() {
                    super::units::hint_card(
                        ui,
                        pal,
                        "No steps needed — this expression is already a single value.",
                    );
                    ui.add_space(6.0);
                } else {
                    for (i, step) in steps.iter().enumerate() {
                        card(ui, pal, |ui| {
                            ui.horizontal(|ui| {
                                let (badge, _) =
                                    ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                                ui.painter().rect_filled(badge, 8.0, pal.key);
                                ui.painter().text(
                                    badge.center(),
                                    Align2::CENTER_CENTER,
                                    format!("{}", i + 1),
                                    theme::font_mono(12.5),
                                    pal.text,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.label(
                                        RichText::new(&step.title)
                                            .font(theme::font_body(12.0))
                                            .color(pal.muted),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&step.detail)
                                                .font(theme::font_mono(15.0))
                                                .color(pal.text),
                                        )
                                        .wrap(),
                                    );
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                }

                // Final result, accent outline.
                super::units::accent_card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Final result")
                                .font(theme::font_body(12.5))
                                .color(pal.muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(crate::convert::format_number(result, lakh))
                                        .font(theme::font_display(28.0))
                                        .color(pal.accent),
                                )
                                .truncate(),
                            );
                        });
                    });
                });
            }
            Err(err) => {
                super::units::error_card(ui, pal, "Cannot solve", &err.to_string());
                ui.add_space(4.0);
                super::units::hint_card(
                    ui,
                    pal,
                    "Try an expression like 12,450 × 1.18 + 320 ÷ 4, or use + − × ÷ ^ % ( ) ! and functions like sqrt( ), sin( ), log( ).",
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Password entropy
// ---------------------------------------------------------------------------

fn password_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if tool_chrome(app, ui, pal, ToolId::PasswordEntropy) {
        return;
    }
    let RustlyApp {
        state,
        password: form,
        ..
    } = app;
    let mut guesses_changed = false;

    super::units::scroll_body(ui, "password_scroll", |ui| {
        // --- Password input card -------------------------------------------
        super::units::accent_card(ui, pal, |ui| {
            ui.label(
                RichText::new("PASSWORD")
                    .font(theme::font_body(11.0))
                    .color(pal.accent),
            );
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let eye_w = 44.0;
                let field_w = (ui.available_width() - eye_w - 8.0).max(60.0);
                ui.add(
                    egui::TextEdit::singleline(&mut form.input)
                        .font(theme::font_mono(19.0))
                        .text_color(pal.text)
                        .hint_text("Type a password")
                        .password(!form.show)
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .desired_width(field_w),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let icon = if form.show {
                        icons::VISIBILITY_OFF
                    } else {
                        icons::VISIBILITY
                    };
                    if icon_button(ui, pal, icon, 40.0, false).clicked() {
                        form.show = !form.show;
                    }
                });
            });
        });
        ui.add_space(6.0);

        let input = form.input.clone();
        let empty = input.is_empty();
        let bits = password_entropy_bits(&input);
        let (strength, level) = if empty {
            ("—", 0u8)
        } else {
            password_strength(bits)
        };
        let gps = crate::convert::parse_number(&form.guesses)
            .filter(|g| g.is_finite() && *g > 0.0)
            .unwrap_or(state.password_guesses);

        // --- Strength / entropy / crack time ---------------------------------
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Strength")
                        .font(theme::font_body(12.0))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let color = match level {
                        0 => pal.muted,
                        1 => pal.danger,
                        _ => pal.accent,
                    };
                    ui.label(
                        RichText::new(strength)
                            .font(theme::font_display(17.0))
                            .color(color),
                    );
                });
            });
            ui.add_space(6.0);

            // Four-segment strength bar.
            let seg_gap = 6.0;
            let total_w = ui.available_width();
            let seg_w = ((total_w - 3.0 * seg_gap) / 4.0).max(8.0);
            let (bar, _) = ui.allocate_exact_size(Vec2::new(total_w, 8.0), Sense::hover());
            for i in 0..4u8 {
                let r = Rect::from_min_size(
                    egui::pos2(bar.left() + f32::from(i) * (seg_w + seg_gap), bar.top()),
                    Vec2::new(seg_w, 8.0),
                );
                let fill = if i < level {
                    if level == 1 {
                        pal.danger
                    } else {
                        pal.accent
                    }
                } else {
                    pal.key
                };
                ui.painter().rect_filled(r, 4.0, fill);
            }
            ui.add_space(10.0);
            hline(ui, pal);
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("Entropy")
                            .font(theme::font_body(12.0))
                            .color(pal.muted),
                    );
                    let bits_text = if empty {
                        "—".to_string()
                    } else {
                        format!("{bits:.1} bits")
                    };
                    ui.label(
                        RichText::new(bits_text)
                            .font(theme::font_display(20.0))
                            .color(pal.text),
                    );
                });
                let right_w = ui.available_width();
                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, 46.0),
                    Layout::top_down(Align::Max),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new("Crack time")
                                .font(theme::font_body(12.0))
                                .color(pal.muted),
                        );
                        let crack = if empty {
                            "—".to_string()
                        } else {
                            crack_time_label(bits, gps)
                        };
                        ui.label(
                            RichText::new(crack)
                                .font(theme::font_display(17.5))
                                .color(pal.text),
                        );
                    },
                );
            });
        });
        ui.add_space(6.0);

        // --- Guesses per second ---------------------------------------------
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Guesses / sec")
                        .font(theme::font_body(12.5))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let resp = super::field(
                        ui,
                        pal,
                        &mut form.guesses,
                        "10000000000",
                        theme::font_mono(13.5),
                        126.0,
                    );
                    if resp.changed() {
                        guesses_changed = true;
                    }
                });
            });
        });
        ui.add_space(6.0);

        // --- Privacy note ----------------------------------------------------
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                ui.painter().text(
                    icon_rect.center(),
                    Align2::CENTER_CENTER,
                    icons::LOCK,
                    theme::font_icon(20.0),
                    pal.accent,
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Not saved or logged. Entropy overestimates strength for common words or patterns.",
                        )
                        .font(theme::font_body(12.5))
                        .color(pal.muted),
                    )
                    .wrap(),
                );
            });
        });
    });

    if guesses_changed {
        if let Some(g) = crate::convert::parse_number(&form.guesses) {
            if g.is_finite() && g > 0.0 {
                state.password_guesses = g;
                let _ = state.save(&crate::storage::state_path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::convert::{
        amount_in_words, cash_totals, password_entropy_bits, password_strength, solve_steps, zakat,
        DENOMINATIONS,
    };

    #[test]
    fn cash_totals_follow_denominations() {
        let mut counts = [0u32; 10];
        assert_eq!(cash_totals(&counts), (0, 0));

        counts[0] = 4; // 4 × 1000
        counts[1] = 6; // 6 × 500
        let (notes, total) = cash_totals(&counts);
        assert_eq!(notes, 10);
        assert_eq!(
            total,
            4 * u64::from(DENOMINATIONS[0]) + 6 * u64::from(DENOMINATIONS[1])
        );
        assert_eq!(total, 7_000);

        // Saturates rather than overflowing on absurd counts.
        let maxed = [u32::MAX; 10];
        let (_, total) = cash_totals(&maxed);
        assert!(total > 0);
    }

    #[test]
    fn words_design_example_matches_reference() {
        let text = amount_in_words(125_450.75, true);
        assert_eq!(
            text,
            "One Lakh Twenty-Five Thousand Four Hundred Fifty Taka and Seventy-Five Paisa"
        );
        let intl = amount_in_words(125_450.75, false);
        assert_eq!(
            intl,
            "One Hundred Twenty-Five Thousand Four Hundred Fifty Taka and Seventy-Five Paisa"
        );
    }

    #[test]
    fn zakat_design_example_is_eligible() {
        let res = zakat(
            240_000.0, 180_000.0, 45_000.0, 320_000.0, 60_000.0, 85_000.0,
        );
        assert!((res.net_assets - 725_000.0).abs() < 1e-6);
        assert!(res.eligible);
        assert!((res.due - 18_125.0).abs() < 1e-6);
    }

    #[test]
    fn zakat_below_nisab_due_zero() {
        let res = zakat(10_000.0, 0.0, 0.0, 0.0, 0.0, 85_000.0);
        assert!(!res.eligible);
        assert_eq!(res.due, 0.0);
    }

    #[test]
    fn steps_design_expression() {
        let (steps, result) = solve_steps("12,450 × 1.18 + 320 ÷ 4", false).expect("valid");
        assert!((result - 14_771.0).abs() < 1e-9);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].detail, "12,450 × 1.18 = 14,691");
        assert_eq!(steps[1].detail, "320 ÷ 4 = 80");
        assert_eq!(steps[2].detail, "14,691 + 80 = 14,771");
    }

    #[test]
    fn steps_plain_number_has_no_steps() {
        let (steps, result) = solve_steps("42", false).expect("valid");
        assert!(steps.is_empty());
        assert_eq!(result, 42.0);
    }

    #[test]
    fn password_design_example_strength() {
        let pw = "Tr0ub4dor&3!x9";
        let bits = password_entropy_bits(pw);
        assert!(bits > 60.0 && bits < 100.0, "bits={bits}");
        assert_eq!(password_strength(bits).0, "Strong");
    }

    #[test]
    fn password_empty_is_zero() {
        assert_eq!(password_entropy_bits(""), 0.0);
    }
}
