//! Calculator and History screens.

use super::{icon_button, pill, section_label, text_w, top_switcher, KeyStyle, RustlyApp, Screen};
use crate::convert::{evaluate_lakh, format_number, EvalError};
use crate::platform::Haptic;
use crate::theme::{self, icons, Palette};
use eframe::egui::{self, Align, Align2, FontId, Key, Layout, Sense, Ui, Vec2};

fn is_operator(c: char) -> bool {
    matches!(c, '+' | '−' | '×' | '÷' | '^')
}

fn ends_with_value(c: Option<char>) -> bool {
    matches!(c, Some(c) if c.is_ascii_digit() || c == ')' || c == 'π' || c == '!' || c == '%')
}

fn clear_all(app: &mut RustlyApp) {
    let st = &mut app.calc;
    st.input.clear();
    st.last_expr = None;
    st.just_evaluated = false;
    st.error = None;
}

/// Apply one calculator key press. `key` is either a literal token to append
/// (`"7"`, `"sin("`, `"+"`, ...) or a control word (`"AC"`, `"DEL"`, `"="`, ...).
pub fn apply_key(app: &mut RustlyApp, key: &str) {
    let lakh = app.state.lakh_crore;
    match key {
        "AC" => clear_all(app),
        "DEL" => {
            let st = &mut app.calc;
            if st.just_evaluated {
                st.input.clear();
                st.last_expr = None;
                st.just_evaluated = false;
            } else {
                st.input.pop();
            }
            st.error = None;
        }
        "DEG" => app.calc.deg = !app.calc.deg,
        "2nd" => app.calc.second = !app.calc.second,
        "=" => {
            let expr = app.calc.input.clone();
            if expr.trim().is_empty() {
                return;
            }
            match evaluate_lakh(&expr, lakh) {
                Ok(value) => {
                    let result = format_number(value, lakh);
                    app.state
                        .add_history(&expr, &format!("= {result}"), value, super::unix_now());
                    app.persist();
                    let st = &mut app.calc;
                    st.last_expr = Some(expr);
                    st.input = result;
                    st.just_evaluated = true;
                    st.error = None;
                }
                Err(err) => {
                    app.calc.error = Some(err.to_string());
                }
            }
        }
        "±" => {
            let st = &mut app.calc;
            st.error = None;
            if st.just_evaluated {
                if let Some(rest) = st.input.strip_prefix('-') {
                    st.input = rest.to_string();
                } else {
                    st.input.insert(0, '-');
                }
            } else if st.input.is_empty() {
                st.input.push('-');
            } else if st.input.starts_with("-(") && st.input.ends_with(')') {
                st.input = st.input[2..st.input.len() - 1].to_string();
            } else if st.input == "-" {
                st.input.clear();
            } else {
                st.input = format!("-({})", st.input);
            }
        }
        "1/x" => {
            let st = &mut app.calc;
            st.error = None;
            if st.input.is_empty() {
                st.input.push_str("1÷(");
            } else {
                let current = st.input.clone();
                if st.just_evaluated {
                    st.last_expr = None;
                    st.just_evaluated = false;
                }
                st.input = format!("1÷({current})");
            }
        }
        "(" => {
            let st = &mut app.calc;
            st.error = None;
            if st.just_evaluated {
                st.input.clear();
                st.last_expr = None;
                st.just_evaluated = false;
            }
            if ends_with_value(st.input.chars().last()) {
                st.input.push('×');
            }
            if st.input.chars().count() < 80 {
                st.input.push('(');
            }
        }
        ")" => {
            let st = &mut app.calc;
            st.error = None;
            let open = st.input.chars().filter(|c| *c == '(').count();
            let close = st.input.chars().filter(|c| *c == ')').count();
            if open > close && st.input.chars().count() < 80 {
                st.input.push(')');
            }
        }
        "π" | "e" => {
            let st = &mut app.calc;
            st.error = None;
            if st.just_evaluated {
                st.input.clear();
                st.last_expr = None;
                st.just_evaluated = false;
            }
            if ends_with_value(st.input.chars().last()) {
                st.input.push('×');
            }
            st.input.push_str(key);
        }
        "%" => {
            let st = &mut app.calc;
            st.error = None;
            if st.just_evaluated {
                st.last_expr = None;
                st.just_evaluated = false;
                st.input.push('%');
            } else if ends_with_value(st.input.chars().last()) {
                st.input.push('%');
            }
        }
        "!" => {
            let st = &mut app.calc;
            st.error = None;
            if ends_with_value(st.input.chars().last()) {
                st.input.push('!');
            }
        }
        "+" | "−" | "×" | "÷" | "^" => {
            let st = &mut app.calc;
            st.error = None;
            if st.just_evaluated {
                st.last_expr = None;
                st.just_evaluated = false;
            }
            match st.input.chars().last() {
                None => {
                    if key == "−" {
                        st.input.push('−');
                    }
                }
                Some(c) if is_operator(c) => {
                    st.input.pop();
                    st.input.push_str(key);
                }
                Some('(') => {
                    if key == "−" {
                        st.input.push('−');
                    }
                }
                _ => st.input.push_str(key),
            }
        }
        _ => {
            // Digits, decimal point, constants and function tokens.
            let st = &mut app.calc;
            st.error = None;
            let is_func = key.ends_with('(');
            let is_digit = !key.is_empty() && key.chars().all(|c| c.is_ascii_digit());
            if st.just_evaluated {
                // A digit or function after "=" starts a fresh calculation.
                st.input.clear();
                st.last_expr = None;
                st.just_evaluated = false;
            }
            if st.input.chars().count() >= 80 {
                return;
            }
            if key == "." {
                let last_num = st
                    .input
                    .rsplit(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .next()
                    .unwrap_or("");
                if last_num.contains('.') {
                    return;
                }
                let last = st.input.chars().last();
                if last.is_none() || matches!(last, Some(c) if is_operator(c) || c == '(') {
                    st.input.push_str("0.");
                } else if ends_with_value(last)
                    && !last.map(|c| c.is_ascii_digit()).unwrap_or(false)
                {
                    st.input.push_str("×0.");
                } else {
                    st.input.push('.');
                }
            } else if is_digit {
                let last = st.input.chars().last();
                if ends_with_value(last) && !last.map(|c| c.is_ascii_digit()).unwrap_or(false) {
                    st.input.push('×');
                }
                // Collapse a leading zero so "0" then "7" becomes "7".
                if st.input == "0" {
                    st.input.clear();
                }
                if st.input == "-0" {
                    st.input = "-".to_string();
                }
                let last_num = st
                    .input
                    .rsplit(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap_or("");
                if last_num == "0" && !st.input.ends_with('.') {
                    st.input.pop();
                }
                st.input.push_str(key);
            } else {
                // Function token such as "sin(".
                if is_func && ends_with_value(st.input.chars().last()) {
                    st.input.push('×');
                }
                st.input.push_str(key);
            }
        }
    }
}

/// Convert a raw keyboard event into a calculator key, if it is one.
fn keyboard_key(key: &Key) -> Option<&'static str> {
    match key {
        Key::Enter => Some("="),
        Key::Backspace => Some("DEL"),
        Key::Escape => Some("AC"),
        _ => None,
    }
}

fn text_key(text: &str) -> Option<&'static str> {
    match text {
        "0" => Some("0"),
        "1" => Some("1"),
        "2" => Some("2"),
        "3" => Some("3"),
        "4" => Some("4"),
        "5" => Some("5"),
        "6" => Some("6"),
        "7" => Some("7"),
        "8" => Some("8"),
        "9" => Some("9"),
        "." => Some("."),
        "+" => Some("+"),
        "-" => Some("−"),
        "*" | "x" | "X" => Some("×"),
        "/" => Some("÷"),
        "^" => Some("^"),
        "%" => Some("%"),
        "(" => Some("("),
        ")" => Some(")"),
        "!" => Some("!"),
        _ => None,
    }
}

fn scientific_pill(
    ui: &mut Ui,
    pal: &Palette,
    active: bool,
    label: &str,
    icon: &str,
) -> egui::Response {
    let font = theme::font_body(13.0);
    let w = text_w(ui, label, &font) + 58.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::click());
    let bg = if active {
        theme::mix(pal.card, pal.accent, 0.16)
    } else if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        theme::mix(pal.card, pal.text, 0.06)
    } else {
        pal.card
    };
    ui.painter().rect_filled(rect, 19.0, bg);
    ui.painter().text(
        egui::pos2(rect.left() + 22.0, rect.center().y),
        Align2::CENTER_CENTER,
        icon,
        theme::font_icon(18.0),
        pal.accent,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        pal.accent,
    );
    resp
}

pub fn calculator_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    // raw keyboard support (desktops / physical keyboards)
    let mut pending: Option<String> = None;
    let events = ui.input(|i| i.events.clone());
    for ev in &events {
        match ev {
            egui::Event::Text(t) => {
                for ch in t.chars() {
                    if let Some(k) = text_key(&ch.to_string()) {
                        pending = Some(k.to_string());
                    }
                }
            }
            egui::Event::Key {
                key, pressed: true, ..
            } => {
                if let Some(k) = keyboard_key(key) {
                    pending = Some(k.to_string());
                }
            }
            _ => {}
        }
    }

    if let Some(target) = top_switcher(ui, pal, Screen::Calculator) {
        match target {
            Screen::Settings => app.push_screen(Screen::Settings, ui.ctx()),
            tab => app.go_tab(tab),
        }
    }
    ui.add_space(4.0);

    let avail_w = ui.available_width();
    let avail_h = ui.available_height();
    let sci = app.calc.scientific;
    let lakh = app.state.lakh_crore;

    let gap = 8.0;
    let sci_gap = 6.0;
    let control_h = 38.0;
    let sci_rows_h = if sci {
        3.0 * 40.0 + 2.0 * sci_gap + 8.0
    } else {
        0.0
    };
    let fixed = control_h + 8.0 + 8.0 + sci_rows_h + 4.0 * gap;
    let row_h = ((avail_h - fixed - 92.0) / 5.0).clamp(44.0, 58.0);
    let expr_h = (avail_h - fixed - 5.0 * row_h - 8.0).max(72.0);

    let (expr_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, expr_h), Sense::hover());
    paint_expression(app, ui, pal, expr_rect, lakh);

    // --- Scientific toggle + history/backspace shortcuts ---------------------
    ui.horizontal(|ui| {
        ui.set_min_height(control_h);
        if scientific_pill(ui, pal, sci, "Scientific", icons::FUNCTIONS).clicked() {
            pending = Some("__SCI__".to_string());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, pal, icons::BACKSPACE, 38.0, false).clicked() {
                pending = Some("DEL".to_string());
            }
            if icon_button(ui, pal, icons::HISTORY, 38.0, false).clicked() {
                pending = Some("__HISTORY__".to_string());
            }
        });
    });
    ui.add_space(8.0);

    // --- Scientific rows ------------------------------------------------------
    if sci {
        let second = app.calc.second;
        let deg = app.calc.deg;
        let sci_gap_x = 6.0;
        let w = (avail_w - sci_gap_x * 4.0) / 5.0;
        let h = 40.0;

        let row1: [(&str, &str); 5] = if second {
            if deg {
                [
                    ("sin⁻¹", "asind("),
                    ("cos⁻¹", "acosd("),
                    ("tan⁻¹", "atand("),
                    ("eˣ", "exp("),
                    ("10ˣ", "10^("),
                ]
            } else {
                [
                    ("sin⁻¹", "asin("),
                    ("cos⁻¹", "acos("),
                    ("tan⁻¹", "atan("),
                    ("eˣ", "exp("),
                    ("10ˣ", "10^("),
                ]
            }
        } else if deg {
            [
                ("sin", "sind("),
                ("cos", "cosd("),
                ("tan", "tand("),
                ("ln", "ln("),
                ("log", "log("),
            ]
        } else {
            [
                ("sin", "sin("),
                ("cos", "cos("),
                ("tan", "tan("),
                ("ln", "ln("),
                ("log", "log("),
            ]
        };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = sci_gap;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sci_gap_x;
                for (label, token) in row1 {
                    if super::key(ui, pal, label, w, h, KeyStyle::Num, 13.0).clicked() {
                        pending = Some(token.to_string());
                    }
                }
            });
            let row2: [(&str, &str); 5] = if second {
                [
                    ("∛", "cbrt("),
                    ("xʸ", "^"),
                    ("1/x", "1/x"),
                    ("π", "π"),
                    ("e", "e"),
                ]
            } else {
                [
                    ("√", "sqrt("),
                    ("xʸ", "^"),
                    ("1/x", "1/x"),
                    ("π", "π"),
                    ("e", "e"),
                ]
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sci_gap_x;
                for (label, token) in row2 {
                    if super::key(ui, pal, label, w, h, KeyStyle::Num, 13.5).clicked() {
                        pending = Some(token.to_string());
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sci_gap_x;
                // DEG/RAD toggle
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
                let bg = if resp.is_pointer_button_down_on() {
                    pal.key_pressed
                } else {
                    pal.card
                };
                ui.painter().rect_filled(rect, 13.0, bg);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    if deg { "DEG" } else { "RAD" },
                    theme::font_body(13.0),
                    pal.accent,
                );
                if resp.clicked() {
                    pending = Some("DEG".to_string());
                }
                // 2nd toggle
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
                let bg = if second {
                    theme::mix(pal.card, pal.accent, 0.18)
                } else if resp.is_pointer_button_down_on() {
                    pal.key_pressed
                } else {
                    pal.card
                };
                ui.painter().rect_filled(rect, 13.0, bg);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "2nd",
                    theme::font_display(13.5),
                    if second { pal.accent } else { pal.text },
                );
                if resp.clicked() {
                    pending = Some("2nd".to_string());
                }
                for (label, token) in [("(", "("), (")", ")"), ("x!", "!")] {
                    if super::key(ui, pal, label, w, h, KeyStyle::Num, 13.5).clicked() {
                        pending = Some(token.to_string());
                    }
                }
            });
        });
        ui.add_space(8.0);
    }

    // --- Main keypad ----------------------------------------------------------
    let op_w = (avail_w * 0.29).max(84.0);
    let digit_w = (avail_w - op_w - gap * 3.0) / 3.0;
    let num_font = 19.0;
    let func_font = 17.0;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for label in ["AC", "±", "%"] {
            if super::key(ui, pal, label, digit_w, row_h, KeyStyle::Func, func_font).clicked() {
                pending = Some(label.to_string());
            }
        }
        if super::key(ui, pal, "÷", op_w, row_h, KeyStyle::Op, 22.0).clicked() {
            pending = Some("÷".to_string());
        }
    });
    let grid: [[(&str, &str); 4]; 3] = [
        [("7", "7"), ("8", "8"), ("9", "9"), ("×", "×")],
        [("4", "4"), ("5", "5"), ("6", "6"), ("−", "−")],
        [("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
    ];
    for row in grid {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, token) in row {
                let is_op = matches!(label, "×" | "−" | "+");
                let w = if is_op { op_w } else { digit_w };
                let style = if is_op { KeyStyle::Op } else { KeyStyle::Num };
                let fs = if is_op { 22.0 } else { num_font };
                if super::key(ui, pal, label, w, row_h, style, fs).clicked() {
                    pending = Some(token.to_string());
                }
            }
        });
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        if super::key(
            ui,
            pal,
            "0",
            digit_w * 2.0 + gap,
            row_h,
            KeyStyle::Num,
            num_font,
        )
        .clicked()
        {
            pending = Some("0".to_string());
        }
        if super::key(ui, pal, ".", digit_w, row_h, KeyStyle::Num, num_font).clicked() {
            pending = Some(".".to_string());
        }
        if super::key(ui, pal, "=", op_w, row_h, KeyStyle::Op, 22.0).clicked() {
            pending = Some("=".to_string());
        }
    });

    if let Some(action) = pending {
        match action.as_str() {
            "__SCI__" => {
                app.buzz_light();
                app.calc.scientific = !app.calc.scientific;
            }
            "__HISTORY__" => {
                app.buzz_light();
                app.push_screen(Screen::History, ui.ctx());
            }
            key => {
                app.buzz_light();
                apply_key(app, key);
            }
        }
    }
}

fn paint_expression(app: &RustlyApp, ui: &Ui, pal: &Palette, rect: egui::Rect, lakh: bool) {
    let painter = ui.painter();
    let right = rect.right();
    let bottom = rect.bottom() - 2.0;
    let max_w = rect.width();

    let st = &app.calc;
    let live: Option<Result<f64, EvalError>> = if st.input.is_empty() {
        None
    } else {
        Some(evaluate_lakh(&st.input, lakh))
    };

    if st.just_evaluated {
        if let Some(expr) = &st.last_expr {
            let top_font = fit_size(ui, expr, theme::font_display(19.0), 19.0, max_w);
            let res_font = fit_size(ui, &st.input, theme::font_display(46.0), 46.0, max_w);
            let res_rect = painter.text(
                egui::pos2(right, bottom),
                Align2::RIGHT_BOTTOM,
                st.input.as_str(),
                res_font,
                pal.text,
            );
            painter.text(
                egui::pos2(right, res_rect.top() - 8.0),
                Align2::RIGHT_BOTTOM,
                expr.as_str(),
                top_font,
                pal.muted,
            );
        }
        return;
    }

    let result_text = match &live {
        Some(Ok(v)) => format_number(*v, lakh),
        _ => String::new(),
    };
    let mut top_text = st.input.clone();
    if top_text.is_empty() {
        top_text = "0".to_string();
    }
    let top_color = if st.input.is_empty() {
        pal.muted
    } else {
        pal.text
    };
    let top_font = fit_size(ui, &top_text, theme::font_body(22.0), 22.0, max_w);
    let top_rect = painter.text(
        egui::pos2(right, bottom),
        Align2::RIGHT_BOTTOM,
        top_text.as_str(),
        top_font,
        top_color,
    );

    if let Some(err) = &st.error {
        // Error replaces the preview.
        painter.text(
            egui::pos2(right, top_rect.top() - 10.0),
            Align2::RIGHT_BOTTOM,
            err.as_str(),
            fit_size(ui, err, theme::font_display(20.0), 20.0, max_w),
            pal.accent,
        );
    } else if !result_text.is_empty() {
        let res_font = fit_size(ui, &result_text, theme::font_display(44.0), 44.0, max_w);
        let desired = painter.text(
            egui::pos2(right, top_rect.top() - 8.0),
            Align2::RIGHT_BOTTOM,
            result_text.as_str(),
            res_font,
            theme::mix(pal.text, pal.bg, 0.18),
        );
        let _ = desired;
    } else if st.input.is_empty() {
        // hint line above the muted zero
        painter.text(
            egui::pos2(right, top_rect.top() - 6.0),
            Align2::RIGHT_BOTTOM,
            "Enter an expression",
            theme::font_body(13.0),
            pal.muted,
        );
    }
}

fn fit_size(ui: &Ui, text: &str, font: FontId, base: f32, max_w: f32) -> FontId {
    let w = text_w(ui, text, &font);
    if w > max_w && w > 0.0 {
        FontId::new((base * max_w / w).max(14.0), font.family)
    } else {
        font
    }
}

// ---------------------------------------------------------------------------
// History
// ---------------------------------------------------------------------------

pub fn history_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    let mut clear = false;
    let mut picked: Option<String> = None;
    let back = super::header(ui, pal, "History", |ui| {
        if pill(ui, pal, "Clear", false).clicked() {
            clear = true;
        }
    });
    if back {
        app.buzz_light();
        app.back(ui.ctx());
        return;
    }

    let entries: Vec<_> = app.state.history.iter().rev().cloned().collect();
    if entries.is_empty() {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(icons::HISTORY)
                    .font(theme::font_icon(44.0))
                    .color(pal.muted),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("No calculations yet")
                    .font(theme::font_display(17.0))
                    .color(pal.text),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Results you calculate will show up here.")
                    .font(theme::font_body(13.0))
                    .color(pal.muted),
            );
        });
    } else {
        let today = super::unix_now() / 86_400;
        egui::ScrollArea::vertical()
            .id_salt("history_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut current_group = "";
                for entry in &entries {
                    let days = today.saturating_sub(entry.timestamp / 86_400);
                    let group = match days {
                        0 => "TODAY",
                        1 => "YESTERDAY",
                        _ => "EARLIER",
                    };
                    if group != current_group {
                        current_group = group;
                        ui.add_space(6.0);
                        section_label(ui, pal, group);
                    }
                    let clicked = super::card(ui, pal, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width() - 26.0).max(40.0));
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&entry.expression)
                                            .font(theme::font_body(13.0))
                                            .color(pal.muted),
                                    )
                                    .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&entry.result)
                                            .font(theme::font_display(20.0))
                                            .color(pal.text),
                                    )
                                    .truncate(),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    egui::RichText::new(icons::ARROW_FORWARD)
                                        .font(theme::font_icon(18.0))
                                        .color(pal.muted),
                                );
                            });
                        });
                        ui.interact(
                            ui.max_rect(),
                            ui.scope_id()
                                .with(("history_row", entry.timestamp, &entry.expression)),
                            Sense::click(),
                        )
                        .clicked()
                    });
                    if clicked {
                        picked = Some(entry.expression.clone());
                    }
                    ui.add_space(2.0);
                }
                ui.add_space(12.0);
            });
    }

    if clear {
        app.buzz(Haptic::Medium);
        app.state.clear_history();
        app.persist();
        app.toast_now(ui, "History cleared", false);
    }
    if let Some(expr) = picked {
        app.buzz_light();
        app.calc.input = expr;
        app.calc.last_expr = None;
        app.calc.just_evaluated = false;
        app.calc.error = None;
        app.go_tab(Screen::Calculator);
    }
}
