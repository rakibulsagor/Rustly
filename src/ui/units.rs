//! Converter & utility screens: unit converters, currency, discount, EMI,
//! bill split, BMI, land, numeral systems, programmer, subnet, hash/Base64, GPA.

use super::{
    card, chip, field_full, hscroll, labelled_field, pill, primary_button, result_hero,
    section_label, tool_header, RustlyApp, ToolId, UnitState,
};
use crate::convert::{
    base64_decode, base64_encode, bill_split, bmi, bmi_category, convert_currency,
    convert_temperature, convert_units, currencies_with_overrides, digit_value, discount, emi,
    eval_programmer, format_fixed, format_number, format_radix, format_radix_grouped, gpa,
    grade_point, land_convert, land_unit_sqft, md5_hex, parse_lenient, parse_number, sha256_hex,
    subnet_info, unit_label, LandConfig, Unit, AREA_UNITS, DATA_UNITS, LAND_UNITS, LENGTH_UNITS,
    MASS_UNITS, SPEED_UNITS, TEMPERATURE_UNITS, TIME_UNITS, UGC_GRADES, VOLUME_UNITS,
};
use crate::theme::{self, icons, Palette};
use eframe::egui::{
    self, Align, Align2, FontId, Frame, Layout, Margin, Response, RichText, Sense, Stroke, Ui, Vec2,
};

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

pub fn scroll_body(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            add(ui);
            ui.add_space(16.0);
        });
}

/// Card frame with the accent hairline used for key inputs and totals.
pub fn accent_frame(pal: &Palette) -> Frame {
    Frame::new()
        .fill(pal.card)
        .corner_radius(theme::RADIUS)
        .stroke(Stroke::new(1.0, pal.accent))
        .inner_margin(Margin::same(16))
}

pub fn accent_card<R>(ui: &mut Ui, pal: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    accent_frame(pal)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Draws the standard tool header (back + title + star). Returns true when
/// Back was tapped (caller should return immediately).
pub fn header_star(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette, tool: ToolId) -> bool {
    let fav = app.state.is_favorite(tool.id());
    let (back, star) = tool_header(ui, pal, tool, fav);
    if star {
        app.toggle_favorite(tool, ui);
    }
    if back {
        app.buzz_light();
        app.back(ui.ctx());
        true
    } else {
        false
    }
}

pub fn kv_row(ui: &mut Ui, pal: &Palette, label: &str, value: &str, mono: bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(theme::font_body(12.5))
                .color(pal.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = if mono {
                RichText::new(value)
                    .font(theme::font_mono(13.5))
                    .color(pal.text)
            } else {
                RichText::new(value)
                    .font(theme::font_body(14.0))
                    .color(pal.text)
            };
            ui.add(egui::Label::new(text).truncate());
        });
    });
}

pub fn hint_card(ui: &mut Ui, pal: &Palette, text: &str) {
    card(ui, pal, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .font(theme::font_body(12.5))
                    .color(pal.muted),
            )
            .wrap(),
        );
    });
}

pub fn error_card(ui: &mut Ui, pal: &Palette, title: &str, detail: &str) {
    card(ui, pal, |ui| {
        ui.label(
            RichText::new(title)
                .font(theme::font_display(16.0))
                .color(pal.accent),
        );
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(detail)
                    .font(theme::font_body(12.5))
                    .color(pal.muted),
            )
            .wrap(),
        );
    });
}

/// Orange rounded-square swap button centered between the two unit cards.
fn swap_pill(ui: &mut Ui, pal: &Palette) -> bool {
    ui.vertical_centered(|ui| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
        let bg = if resp.is_pointer_button_down_on() {
            pal.accent_pressed
        } else {
            pal.accent
        };
        ui.painter().rect_filled(rect, 14.0, bg);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icons::SWAP_VERT,
            theme::font_icon(22.0),
            pal.on_accent,
        );
        resp.clicked()
    })
    .inner
}

fn unit_chips(ui: &mut Ui, pal: &Palette, id: &str, labels: &[&str], selected: &mut usize) {
    hscroll(ui, id, |ui| {
        for (i, label) in labels.iter().enumerate() {
            if chip(ui, pal, label, i == *selected).clicked() {
                *selected = i;
            }
        }
    });
}

fn swap_action(swapped: bool, ui: &Ui) {
    if swapped {
        let _ = ui;
    }
}

// ---------------------------------------------------------------------------
// Unit converters (Length, Mass, Area, Time, Data, Volume, Speed, Temperature)
// ---------------------------------------------------------------------------

pub fn unit_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette, tool: ToolId) {
    if header_star(app, ui, pal, tool) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let table: &'static [Unit] = match tool {
        ToolId::Length => LENGTH_UNITS,
        ToolId::Mass => MASS_UNITS,
        ToolId::Area => AREA_UNITS,
        ToolId::Time => TIME_UNITS,
        ToolId::Data => DATA_UNITS,
        ToolId::Volume => VOLUME_UNITS,
        ToolId::Speed => SPEED_UNITS,
        _ => TEMPERATURE_UNITS,
    };
    let is_temp = tool == ToolId::Temperature;
    let st: &mut UnitState = app.unit_state(tool);
    let n = table.len();
    if st.from >= n {
        st.from = 0;
    }
    if st.to >= n {
        st.to = 1.min(n.saturating_sub(1));
    }
    let mut swap = false;

    let value = parse_lenient(&st.value);
    let from_unit = table[st.from];
    let to_unit = table[st.to];
    let result = if is_temp {
        convert_temperature(value, st.from, st.to)
    } else {
        convert_units(value, &from_unit, &to_unit)
    };
    let one = if is_temp {
        convert_temperature(1.0, st.from, st.to)
    } else {
        convert_units(1.0, &from_unit, &to_unit)
    };
    let from_label = unit_label(&from_unit);
    let to_label = unit_label(&to_unit);
    let symbols: Vec<&str> = table.iter().map(|u| u.symbol).collect();
    let scroll_id = format!("unit_scroll_{}", tool.id());

    scroll_body(ui, &scroll_id, |ui| {
        // --- Input card -----------------------------------------------------
        accent_card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("AMOUNT")
                        .font(theme::font_body(11.0))
                        .color(pal.accent),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if is_temp {
                            from_unit.symbol.to_string()
                        } else {
                            from_label.clone()
                        })
                        .font(theme::font_body(12.0))
                        .color(pal.muted),
                    );
                });
            });
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut st.value,
                "Enter value",
                theme::font_display(30.0),
            );
        });
        ui.add_space(2.0);
        unit_chips(
            ui,
            pal,
            &format!("unit_from_{}", tool.id()),
            &symbols,
            &mut st.from,
        );
        ui.add_space(4.0);

        let swap_clicked = swap_pill(ui, pal);
        if swap_clicked {
            swap = true;
        }
        ui.add_space(4.0);

        // --- Result card ----------------------------------------------------
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("CONVERTED")
                        .font(theme::font_body(11.0))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if is_temp {
                            to_unit.symbol.to_string()
                        } else {
                            to_label.clone()
                        })
                        .font(theme::font_body(12.0))
                        .color(pal.muted),
                    );
                });
            });
            ui.add_space(2.0);
            let text = format_number(result, lakh);
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme::font_display(34.0))
                        .color(pal.accent),
                )
                .truncate(),
            );
            ui.add_space(2.0);
            let note = format!(
                "1 {} = {} {}",
                from_unit.symbol,
                format_number(one, lakh),
                to_unit.symbol
            );
            ui.label(
                RichText::new(note)
                    .font(theme::font_body(12.5))
                    .color(pal.muted),
            );
        });
        ui.add_space(2.0);
        unit_chips(
            ui,
            pal,
            &format!("unit_to_{}", tool.id()),
            &symbols,
            &mut st.to,
        );
        ui.add_space(6.0);

        // --- Quick reference -------------------------------------------------
        hint_card(
            ui,
            pal,
            &format!(
                "{} converts directly to {}. Swap to reverse the direction.",
                unit_label(&table[st.from]),
                unit_label(&table[st.to])
            ),
        );
    });

    if swap {
        std::mem::swap(&mut st.from, &mut st.to);
    }
    swap_action(false, ui);
}

// ---------------------------------------------------------------------------
// Currency (offline, editable indicative rates, BDT base)
// ---------------------------------------------------------------------------

fn rate_summary(
    from_code: &str,
    to_code: &str,
    from_rate: f64,
    to_rate: f64,
    lakh: bool,
) -> String {
    let ratio = if to_rate > 0.0 {
        from_rate / to_rate
    } else {
        f64::NAN
    };
    format!(
        "1 {} = {} {}",
        from_code,
        format_number(ratio, lakh),
        to_code
    )
}

pub fn currency_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Currency) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let mut copy_req: Option<String> = None;
    let mut toast: Option<String> = None;
    let mut swap = false;

    scroll_body(ui, "currency_scroll", |ui| {
        let list = currencies_with_overrides(&app.state.currency_rates);
        if list.len() < 2 {
            return;
        }
        if app.currency.from >= list.len() {
            app.currency.from = 1;
        }
        if app.currency.to >= list.len() {
            app.currency.to = 0;
        }
        // Seed rate editor buffers from the effective rates.
        for c in &list {
            app.currency
                .rate_bufs
                .entry(c.code.clone())
                .or_insert_with(|| format!("{}", c.bdt_per_unit));
        }

        let from_cur = list[app.currency.from].clone();
        let to_cur = list[app.currency.to].clone();

        // --- Amount card ----------------------------------------------------
        accent_card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("AMOUNT")
                        .font(theme::font_body(11.0))
                        .color(pal.accent),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(&from_cur.name)
                            .font(theme::font_body(12.0))
                            .color(pal.muted),
                    );
                });
            });
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut app.currency.amount,
                "Enter amount",
                theme::font_display(30.0),
            );
        });
        ui.add_space(2.0);
        let codes: Vec<&str> = list.iter().map(|c| c.code.as_str()).collect();
        unit_chips(ui, pal, "currency_from", &codes, &mut app.currency.from);
        ui.add_space(4.0);

        if swap_pill(ui, pal) {
            swap = true;
        }
        ui.add_space(4.0);

        // --- Converted card -------------------------------------------------
        let amount = parse_lenient(&app.currency.amount);
        let converted = convert_currency(amount, from_cur.bdt_per_unit, to_cur.bdt_per_unit)
            .unwrap_or(f64::NAN);
        let converted_text = format!("{} {}", format_fixed(converted, 2, lakh), to_cur.code);
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("CONVERTED")
                        .font(theme::font_body(11.0))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pill(ui, pal, "Copy", false).clicked() {
                        copy_req = Some(converted_text.clone());
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    RichText::new(&converted_text)
                        .font(theme::font_display(32.0))
                        .color(pal.accent),
                )
                .truncate(),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(rate_summary(
                    &from_cur.code,
                    &to_cur.code,
                    from_cur.bdt_per_unit,
                    to_cur.bdt_per_unit,
                    lakh,
                ))
                .font(theme::font_body(12.5))
                .color(pal.muted),
            );
        });
        ui.add_space(2.0);
        let codes_to: Vec<&str> = list.iter().map(|c| c.code.as_str()).collect();
        unit_chips(ui, pal, "currency_to", &codes_to, &mut app.currency.to);

        // --- Rate editor ----------------------------------------------------
        ui.add_space(10.0);
        let open = app.currency.show_rates;
        ui.vertical_centered(|ui| {
            if pill(
                ui,
                pal,
                if open { "Hide rates" } else { "Edit rates" },
                open,
            )
            .clicked()
            {
                app.currency.show_rates = !open;
            }
        });
        ui.add_space(4.0);
        if app.currency.show_rates {
            hint_card(
                ui,
                pal,
                "Offline indicative rates. BDT is the base (1.00). Edit how many BDT one unit is worth; valid changes are saved on this device.",
            );
            ui.add_space(2.0);
            let mut restore = false;
            let mut save = false;
            for c in &list {
                card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.set_width((ui.available_width() - 108.0).max(70.0));
                            ui.label(
                                RichText::new(&c.code)
                                    .font(theme::font_display(15.0))
                                    .color(pal.text),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&c.name)
                                        .font(theme::font_body(11.5))
                                        .color(pal.muted),
                                )
                                .truncate(),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if c.code == "BDT" {
                                ui.label(
                                    RichText::new("1.00")
                                        .font(theme::font_mono(14.0))
                                        .color(pal.muted),
                                );
                            } else {
                                let buf = app
                                    .currency
                                    .rate_bufs
                                    .entry(c.code.clone())
                                    .or_insert_with(|| format!("{}", c.bdt_per_unit));
                                let resp = super::field(
                                    ui,
                                    pal,
                                    buf,
                                    "rate",
                                    theme::font_mono(14.0),
                                    68.0,
                                );
                                if resp.changed() {
                                    if let Some(rate) = parse_number(buf) {
                                        if rate.is_finite() && rate > 0.0 {
                                            app.state.currency_rates.insert(c.code.clone(), rate);
                                            save = true;
                                        }
                                    }
                                }
                            }
                        });
                    });
                });
                ui.add_space(2.0);
            }
            ui.vertical_centered(|ui| {
                if pill(ui, pal, "Restore default rates", false).clicked() {
                    restore = true;
                }
            });
            if restore {
                app.state.currency_rates.clear();
                app.currency.rate_bufs.clear();
                let _ = app.state.save(&crate::storage::state_path());
                toast = Some("Default rates restored".to_string());
            } else if save {
                let _ = app.state.save(&crate::storage::state_path());
            }
        }
    });

    if swap {
        std::mem::swap(&mut app.currency.from, &mut app.currency.to);
    }
    if let Some(text) = copy_req {
        app.buzz_light();
        app.copy(ui, &text);
    }
    if let Some(msg) = toast {
        app.toast_now(ui, &msg, false);
    }
}

// ---------------------------------------------------------------------------
// Discount
// ---------------------------------------------------------------------------

pub fn discount_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Discount) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let form = &mut app.discount;
    scroll_body(ui, "discount_scroll", |ui| {
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("ORIGINAL PRICE (BDT)")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(ui, pal, &mut form.price, "0", theme::font_display(26.0));
            ui.add_space(10.0);
            ui.label(
                RichText::new("DISCOUNT %")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(ui, pal, &mut form.percent, "0", theme::font_display(26.0));
        });
        ui.add_space(6.0);

        let price = parse_lenient(&form.price);
        let percent = parse_lenient(&form.percent);
        match discount(price, percent) {
            Some((final_price, saved)) => {
                result_hero(
                    ui,
                    pal,
                    "FINAL PRICE",
                    &format!("{} BDT", format_fixed(final_price, 2, lakh)),
                    true,
                    &format!(
                        "You save {} BDT ({}% off).",
                        format_fixed(saved, 2, lakh),
                        format_number(percent, false)
                    ),
                );
                ui.add_space(4.0);
                card(ui, pal, |ui| {
                    kv_row(
                        ui,
                        pal,
                        "Original price",
                        &format!("{} BDT", format_fixed(price, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Discount amount",
                        &format!("− {} BDT", format_fixed(saved, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Discount rate",
                        &format!("{}%", format_number(percent, false)),
                        false,
                    );
                });
            }
            None => {
                result_hero(ui, pal, "FINAL PRICE", "—", false, "");
                ui.add_space(4.0);
                error_card(
                    ui,
                    pal,
                    "Enter valid values",
                    "Price must be 0 or more, and the discount must be between 0% and 100%.",
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// EMI
// ---------------------------------------------------------------------------

pub fn emi_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Emi) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let form = &mut app.emi;
    scroll_body(ui, "emi_scroll", |ui| {
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("LOAN AMOUNT (BDT)")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(ui, pal, &mut form.principal, "0", theme::font_display(26.0));
            ui.add_space(10.0);
            let half = (ui.available_width() - 12.0) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                labelled_field(ui, pal, "ANNUAL INTEREST %", &mut form.rate, "10", half);
                labelled_field(ui, pal, "TENURE (MONTHS)", &mut form.months, "60", half);
            });
        });
        ui.add_space(6.0);

        let principal = parse_lenient(&form.principal);
        let rate = parse_lenient(&form.rate);
        let months_f = parse_lenient(&form.months);
        let months = if months_f.is_finite() && months_f > 0.0 && months_f < 1200.0 {
            months_f.round() as u32
        } else {
            0
        };
        match emi(principal, rate, months) {
            Some(res) => {
                result_hero(
                    ui,
                    pal,
                    "MONTHLY EMI",
                    &format!("{} BDT", format_fixed(res.monthly, 2, lakh)),
                    true,
                    &format!(
                        "{months} monthly payments at {}% per year.",
                        format_number(rate, false)
                    ),
                );
                ui.add_space(4.0);
                card(ui, pal, |ui| {
                    kv_row(
                        ui,
                        pal,
                        "Principal",
                        &format!("{} BDT", format_fixed(principal, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Total interest",
                        &format!("{} BDT", format_fixed(res.total_interest, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Total payment",
                        &format!("{} BDT", format_fixed(res.total_payment, 2, lakh)),
                        false,
                    );
                });
            }
            None => {
                result_hero(ui, pal, "MONTHLY EMI", "—", false, "");
                ui.add_space(4.0);
                error_card(
                    ui,
                    pal,
                    "Enter valid loan details",
                    "Loan amount and interest must be 0 or more, and the tenure must be at least 1 month.",
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Bill split
// ---------------------------------------------------------------------------

pub fn bill_split_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::BillSplit) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let form = &mut app.bill;
    scroll_body(ui, "bill_scroll", |ui| {
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("BILL AMOUNT (BDT)")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(ui, pal, &mut form.total, "0", theme::font_display(26.0));
            ui.add_space(10.0);
            let half = (ui.available_width() - 12.0) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                labelled_field(ui, pal, "PEOPLE", &mut form.people, "1", half);
                labelled_field(ui, pal, "TIP %", &mut form.tip, "0", half);
            });
        });
        ui.add_space(6.0);

        let total = parse_lenient(&form.total);
        let people_f = parse_lenient(&form.people);
        let people = if people_f.is_finite() && people_f >= 1.0 && people_f < 10_000.0 {
            people_f.round() as u32
        } else {
            0
        };
        let tip_percent = parse_lenient(&form.tip);
        match bill_split(total, people, tip_percent) {
            Some(res) => {
                result_hero(
                    ui,
                    pal,
                    &format!(
                        "PER PERSON · {people} {}",
                        if people == 1 { "person" } else { "people" }
                    ),
                    &format!("{} BDT", format_fixed(res.per_person, 2, lakh)),
                    true,
                    &format!(
                        "Tip {} BDT · Total {} BDT",
                        format_fixed(res.tip, 2, lakh),
                        format_fixed(res.total, 2, lakh)
                    ),
                );
                ui.add_space(4.0);
                card(ui, pal, |ui| {
                    kv_row(
                        ui,
                        pal,
                        "Bill",
                        &format!("{} BDT", format_fixed(total, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        &format!("Tip ({})", format_number(tip_percent, false)),
                        &format!("{} BDT", format_fixed(res.tip, 2, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Total",
                        &format!("{} BDT", format_fixed(res.total, 2, lakh)),
                        false,
                    );
                });
            }
            None => {
                result_hero(ui, pal, "PER PERSON", "—", false, "");
                ui.add_space(4.0);
                error_card(
                    ui,
                    pal,
                    "Enter valid bill details",
                    "The bill and tip must be 0 or more, and there must be at least 1 person.",
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// BMI
// ---------------------------------------------------------------------------

pub fn bmi_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Bmi) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let form = &mut app.bmi;
    scroll_body(ui, "bmi_scroll", |ui| {
        card(ui, pal, |ui| {
            let half = (ui.available_width() - 12.0) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                labelled_field(ui, pal, "WEIGHT (KG)", &mut form.weight, "70", half);
                labelled_field(ui, pal, "HEIGHT (CM)", &mut form.height, "170", half);
            });
        });
        ui.add_space(6.0);

        let weight = parse_lenient(&form.weight);
        let height = parse_lenient(&form.height);
        match bmi(weight, height) {
            Some(value) => {
                let category = bmi_category(value);
                result_hero(
                    ui,
                    pal,
                    "BODY MASS INDEX",
                    &format!("{value:.1}"),
                    true,
                    &format!("{category} · Healthy range is 18.5 – 24.9"),
                );
                ui.add_space(4.0);
                card(ui, pal, |ui| {
                    let cat_color = match category {
                        "Normal" => pal.success,
                        "Obese" => pal.danger,
                        _ => pal.accent,
                    };
                    let (rect, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
                    ui.painter()
                        .rect_filled(rect, 20.0, theme::mix(pal.card, cat_color, 0.18));
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        category,
                        theme::font_display(15.0),
                        cat_color,
                    );
                    ui.add_space(8.0);
                    kv_row(
                        ui,
                        pal,
                        "Weight",
                        &format!("{} kg", format_number(weight, lakh)),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Height",
                        &format!("{} cm", format_number(height, lakh)),
                        false,
                    );
                });
                ui.add_space(4.0);
                hint_card(
                    ui,
                    pal,
                    "BMI is a screening measure. Muscle mass, pregnancy and age can make it less accurate — talk to a clinician for a health assessment.",
                );
            }
            None => {
                result_hero(ui, pal, "BODY MASS INDEX", "—", false, "");
                ui.add_space(4.0);
                error_card(
                    ui,
                    pal,
                    "Enter valid measurements",
                    "Weight and height must both be greater than zero.",
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Land (Decimal / Katha / Bigha / Sq. Foot, editable definitions)
// ---------------------------------------------------------------------------

fn positive_land_value(buf: &str, fallback: f64) -> f64 {
    match parse_number(buf) {
        Some(v) if v.is_finite() && v > 0.0 => v,
        _ => fallback,
    }
}

pub fn land_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Land) {
        return;
    }
    let lakh = app.state.lakh_crore;
    let RustlyApp {
        state, land: form, ..
    } = app;
    let mut swap = false;
    let mut save = false;
    let mut reset_defs = false;

    scroll_body(ui, "land_scroll", |ui| {
        // Definitions are edited live; invalid text keeps the last good value.
        let cfg = LandConfig {
            katha_sqft: positive_land_value(&form.katha, state.land.katha_sqft),
            bigha_katha: positive_land_value(&form.bigha_katha, state.land.bigha_katha),
            decimal_sqft: positive_land_value(&form.decimal, state.land.decimal_sqft),
        };
        if (cfg.katha_sqft - state.land.katha_sqft).abs() > 1e-9
            || (cfg.bigha_katha - state.land.bigha_katha).abs() > 1e-9
            || (cfg.decimal_sqft - state.land.decimal_sqft).abs() > 1e-9
        {
            state.land = cfg;
            save = true;
        }
        let cfg = state.land;
        if form.from >= LAND_UNITS.len() {
            form.from = 0;
        }
        if form.to >= LAND_UNITS.len() {
            form.to = 3;
        }

        // --- Area amount ----------------------------------------------------
        accent_card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("AREA")
                        .font(theme::font_body(11.0))
                        .color(pal.accent),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(LAND_UNITS[form.from])
                            .font(theme::font_body(12.0))
                            .color(pal.muted),
                    );
                });
            });
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.value,
                "Enter area",
                theme::font_display(30.0),
            );
        });
        ui.add_space(2.0);
        let labels: Vec<&str> = LAND_UNITS.to_vec();
        unit_chips(ui, pal, "land_from", &labels, &mut form.from);
        ui.add_space(4.0);

        if swap_pill(ui, pal) {
            swap = true;
        }
        ui.add_space(4.0);

        // --- Converted area -------------------------------------------------
        let value = parse_lenient(&form.value);
        let result = land_convert(value, form.from, form.to, cfg);
        let from_name = LAND_UNITS[form.from];
        let to_name = LAND_UNITS[form.to];
        let total_sqft = land_unit_sqft(form.from, cfg) * value;
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("CONVERTED")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            let text = format!("{} {}", format_number(result, lakh), to_name);
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme::font_display(32.0))
                        .color(pal.accent),
                )
                .truncate(),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "1 {to_name} = {} sq. ft  ·  Total {} sq. ft",
                    format_number(land_unit_sqft(form.to, cfg), lakh),
                    format_number(total_sqft, lakh),
                ))
                .font(theme::font_body(12.0))
                .color(pal.muted),
            );
        });
        ui.add_space(2.0);
        let labels_to: Vec<&str> = LAND_UNITS.to_vec();
        unit_chips(ui, pal, "land_to", &labels_to, &mut form.to);

        // --- Editable unit definitions --------------------------------------
        ui.add_space(8.0);
        section_label(ui, pal, "UNIT DEFINITIONS (EDITABLE)");
        card(ui, pal, |ui| {
            labelled_field(
                ui,
                pal,
                "1 KATHA (SQ. FT)",
                &mut form.katha,
                "720",
                ui.available_width(),
            );
            ui.add_space(8.0);
            labelled_field(
                ui,
                pal,
                "1 BIGHA (KATHA)",
                &mut form.bigha_katha,
                "20",
                ui.available_width(),
            );
            ui.add_space(8.0);
            labelled_field(
                ui,
                pal,
                "1 DECIMAL (SQ. FT)",
                &mut form.decimal,
                "435.6",
                ui.available_width(),
            );
        });
        ui.add_space(4.0);
        hint_card(
            ui,
            pal,
            &format!(
                "Current definitions: 1 Katha = {} sq. ft · 1 Bigha = {} Katha = {} sq. ft · 1 Decimal = {} sq. ft. Defaults follow common Bangladesh land measures. 1 {from_name} = {} sq. ft.",
                format_number(cfg.katha_sqft, lakh),
                format_number(cfg.bigha_katha, lakh),
                format_number(cfg.katha_sqft * cfg.bigha_katha, lakh),
                format_number(cfg.decimal_sqft, lakh),
                format_number(land_unit_sqft(form.from, cfg), lakh),
            ),
        );
        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            if pill(ui, pal, "Reset unit definitions", false).clicked() {
                reset_defs = true;
            }
        });
    });

    if swap {
        std::mem::swap(&mut form.from, &mut form.to);
    }
    if reset_defs {
        state.land = LandConfig::default();
        form.katha = format!("{}", state.land.katha_sqft);
        form.bigha_katha = format!("{}", state.land.bigha_katha);
        form.decimal = format!("{}", state.land.decimal_sqft);
        let _ = state.save(&crate::storage::state_path());
    } else if save {
        let _ = state.save(&crate::storage::state_path());
    }
}

// ---------------------------------------------------------------------------
// Numeral system (base 2..16, up to u128)
// ---------------------------------------------------------------------------

const BASES: [(u32, &str); 4] = [(16, "Hex"), (10, "Dec"), (8, "Oct"), (2, "Bin")];

fn base_name(base: u32) -> &'static str {
    match base {
        16 => "HEX",
        10 => "DEC",
        8 => "OCT",
        2 => "BIN",
        _ => "BASE",
    }
}

fn parse_big(input: &str, base: u32) -> Option<u128> {
    if !(2..=36).contains(&base) {
        return None;
    }
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != ',')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let mut acc: u128 = 0;
    for ch in cleaned.chars() {
        let d = digit_value(ch)?;
        if d >= base {
            return None;
        }
        acc = acc
            .checked_mul(u128::from(base))?
            .checked_add(u128::from(d))?;
    }
    Some(acc)
}

fn format_big(value: u128, base: u32) -> String {
    if !(2..=36).contains(&base) {
        return "—".to_string();
    }
    if value == 0 {
        return "0".to_string();
    }
    let mut n = value;
    let b = u128::from(base);
    let mut digits = Vec::new();
    while n > 0 {
        let d = (n % b) as u32;
        digits.push(char::from_digit(d, base).unwrap_or('?'));
        n /= b;
    }
    digits.iter().rev().collect::<String>().to_uppercase()
}

pub fn numeral_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::NumeralSystem) {
        return;
    }
    let form = &mut app.numeral;
    scroll_body(ui, "numeral_scroll", |ui| {
        let parsed = parse_big(&form.input, form.from_base);

        accent_card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("VALUE ({})", base_name(form.from_base)))
                        .font(theme::font_body(11.0))
                        .color(pal.accent),
                );
            });
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.input,
                "Enter number",
                theme::font_mono(26.0),
            );
        });
        ui.add_space(4.0);

        // Input base chips
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("FROM")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            for (base, label) in BASES {
                if chip(ui, pal, label, form.from_base == base).clicked() {
                    form.from_base = base;
                }
            }
        });
        ui.add_space(4.0);

        // Result
        card(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("RESULT ({})", base_name(form.to_base)))
                        .font(theme::font_body(11.0))
                        .color(pal.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if parsed.is_some() && pill(ui, pal, "Copy", false).clicked() {
                        // handled below via copied flag
                    }
                });
            });
            let out = match parsed {
                Some(v) => format_big(v, form.to_base),
                None => "—".to_string(),
            };
            ui.add(
                egui::Label::new(RichText::new(out).font(theme::font_mono(28.0)).color(
                    if parsed.is_some() {
                        pal.accent
                    } else {
                        pal.muted
                    },
                ))
                .truncate(),
            );
            if parsed.is_none() {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "Not a valid base-{} number (digits 0–{}).",
                        form.from_base,
                        char::from_digit(form.from_base.min(36).saturating_sub(1), 36)
                            .unwrap_or('9')
                            .to_ascii_uppercase()
                    ))
                    .font(theme::font_body(12.0))
                    .color(pal.accent),
                );
            }
        });
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("TO")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            for (base, label) in BASES {
                if chip(ui, pal, label, form.to_base == base).clicked() {
                    form.to_base = base;
                }
            }
        });

        if let Some(v) = parsed {
            ui.add_space(8.0);
            section_label(ui, pal, "ALL BASES");
            card(ui, pal, |ui| {
                for (i, (base, _)) in BASES.iter().enumerate() {
                    if i > 0 {
                        super::hline(ui, pal);
                    }
                    kv_row(ui, pal, base_name(*base), &format_big(v, *base), true);
                }
                super::hline(ui, pal);
                kv_row(
                    ui,
                    pal,
                    "Unsigned 64-bit",
                    &format_big(v & u128::from(u64::MAX), 10),
                    true,
                );
            });
        }
    });
}

// ---------------------------------------------------------------------------
// Programmer (integer expressions with bitwise operators)
// ---------------------------------------------------------------------------

pub fn programmer_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Programmer) {
        return;
    }
    let form = &mut app.programmer;
    let mut op: Option<&'static str> = None;

    scroll_body(ui, "programmer_scroll", |ui| {
        let eval = eval_programmer(&form.expr, form.base);
        let value = eval.as_ref().ok().copied();

        // --- Result card: all four bases ------------------------------------
        card(ui, pal, |ui| {
            for (i, (base, _)) in BASES.iter().enumerate() {
                if i > 0 {
                    super::hline(ui, pal);
                }
                let active = form.base == *base;
                let color = if active { pal.accent } else { pal.text };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(base_name(*base))
                            .font(theme::font_body(11.5))
                            .color(if active { pal.accent } else { pal.muted }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let text = match value {
                            Some(v) => match *base {
                                2 => format_radix_grouped(v, 2).to_uppercase(),
                                b => format_radix(v, b).to_uppercase(),
                            },
                            None => "—".to_string(),
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(text)
                                    .font(theme::font_mono(16.0))
                                    .color(color),
                            )
                            .truncate(),
                        );
                    });
                });
            }
        });
        ui.add_space(4.0);

        // --- Expression -----------------------------------------------------
        card(ui, pal, |ui| {
            ui.label(
                RichText::new(format!("EXPRESSION ({})", base_name(form.base)))
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.expr,
                "e.g. FF & 0F",
                theme::font_mono(22.0),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (base, label) in BASES {
                    if chip(ui, pal, label, form.base == base).clicked() {
                        form.base = base;
                    }
                }
            });
        });
        ui.add_space(4.0);

        // --- Operators ------------------------------------------------------
        hscroll(ui, "programmer_ops", |ui| {
            for (label, token) in [
                ("AND", " & "),
                ("OR", " | "),
                ("XOR", " ^ "),
                ("NOT", "~"),
                ("<<", " << "),
                (">>", " >> "),
                ("+", " + "),
                ("-", " - "),
                ("×", " * "),
                ("÷", " / "),
                ("%", " % "),
                ("(", "("),
                (")", ")"),
                ("AC", ""),
                ("⌫", "\u{8}"),
            ] {
                if chip(ui, pal, label, false).clicked() {
                    op = Some(match label {
                        "AC" => "__CLEAR__",
                        "⌫" => "__BACK__",
                        _ => token,
                    });
                }
            }
        });
        ui.add_space(4.0);

        match &eval {
            Ok(_) => {}
            Err(err) => {
                error_card(ui, pal, "Cannot evaluate", &err.to_string());
                ui.add_space(4.0);
                hint_card(
                    ui,
                    pal,
                    "Digits must be valid for the selected input base (HEX 0–9 A–F, DEC 0–9, OCT 0–7, BIN 0–1). Operators: & | ^ ~ << >> + - * / % and parentheses.",
                );
            }
        }
    });

    if let Some(token) = op {
        match token {
            "__CLEAR__" => form.expr.clear(),
            "\u{8}" => {
                form.expr.pop();
                if form.expr.ends_with(' ') {
                    form.expr.pop();
                }
            }
            token => form.expr.push_str(token),
        }
    }
}

// ---------------------------------------------------------------------------
// Subnet (IPv4 CIDR)
// ---------------------------------------------------------------------------

pub fn subnet_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Subnet) {
        return;
    }
    let form = &mut app.subnet;
    let mut copy_req: Option<String> = None;

    scroll_body(ui, "subnet_scroll", |ui| {
        accent_card(ui, pal, |ui| {
            ui.label(
                RichText::new("IPV4 ADDRESS OR CIDR")
                    .font(theme::font_body(11.0))
                    .color(pal.accent),
            );
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.input,
                "192.168.1.42/24",
                theme::font_mono(22.0),
            );
        });
        ui.add_space(6.0);

        match subnet_info(&form.input) {
            Ok(info) => {
                card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("NETWORK")
                                .font(theme::font_body(11.0))
                                .color(pal.muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill(ui, pal, "Copy all", false).clicked() {
                                copy_req = Some(format!(
                                    "CIDR: {}/{}\nNetwork: {}\nBroadcast: {}\nNetmask: {}\nWildcard: {}\nFirst host: {}\nLast host: {}\nUsable hosts: {}\nTotal addresses: {}",
                                    info.network, info.cidr, info.network, info.broadcast, info.netmask, info.wildcard, info.first_host, info.last_host, info.usable_hosts, info.total_addresses
                                ));
                            }
                        });
                    });
                    let text = format!("{}/{}", info.network, info.cidr);
                    ui.add(
                        egui::Label::new(
                            RichText::new(text)
                                .font(theme::font_mono(26.0))
                                .color(pal.accent),
                        )
                        .truncate(),
                    );
                    ui.label(
                        RichText::new(format!("Input: {}", info.input))
                            .font(theme::font_body(12.0))
                            .color(pal.muted),
                    );
                });
                ui.add_space(4.0);
                card(ui, pal, |ui| {
                    kv_row(ui, pal, "Network address", &info.network, true);
                    super::hline(ui, pal);
                    kv_row(ui, pal, "Broadcast address", &info.broadcast, true);
                    super::hline(ui, pal);
                    kv_row(ui, pal, "Subnet mask", &info.netmask, true);
                    super::hline(ui, pal);
                    kv_row(ui, pal, "Wildcard mask", &info.wildcard, true);
                    super::hline(ui, pal);
                    kv_row(ui, pal, "First usable host", &info.first_host, true);
                    super::hline(ui, pal);
                    kv_row(ui, pal, "Last usable host", &info.last_host, true);
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Usable hosts",
                        &format_number(info.usable_hosts as f64, false),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(
                        ui,
                        pal,
                        "Total addresses",
                        &format_number(info.total_addresses as f64, false),
                        false,
                    );
                    super::hline(ui, pal);
                    kv_row(ui, pal, "Prefix length", &format!("/{}", info.cidr), false);
                });
                ui.add_space(4.0);
                hint_card(
                    ui,
                    pal,
                    "For /31 point-to-point links both addresses are usable; a /32 has a single usable host. Without a /prefix a /32 host route is assumed.",
                );
            }
            Err(err) => {
                error_card(ui, pal, "Invalid IPv4 address", &err);
                ui.add_space(4.0);
                hint_card(
                    ui,
                    pal,
                    "Example: 192.168.1.42/24. The prefix length must be between 0 and 32.",
                );
            }
        }
    });

    if let Some(text) = copy_req {
        app.buzz_light();
        app.copy(ui, &text);
    }
}

// ---------------------------------------------------------------------------
// Hash & Base64
// ---------------------------------------------------------------------------

fn copyable_card(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    value: &str,
    is_error: bool,
    copy_req: &mut Option<String>,
) {
    card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .font(theme::font_body(11.5))
                    .color(pal.muted),
            );
            if !is_error {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pill(ui, pal, "Copy", false).clicked() {
                        *copy_req = Some(value.to_string());
                    }
                });
            }
        });
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .font(theme::font_mono(13.5))
                    .color(if is_error { pal.accent } else { pal.text }),
            )
            .wrap(),
        );
    });
}

pub fn hash_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::HashBase64) {
        return;
    }
    let form = &mut app.hash;
    let mut copy_req: Option<String> = None;

    scroll_body(ui, "hash_scroll", |ui| {
        accent_card(ui, pal, |ui| {
            ui.label(
                RichText::new("TEXT INPUT")
                    .font(theme::font_body(11.0))
                    .color(pal.accent),
            );
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.input,
                "Type text to hash or encode",
                theme::font_body(16.0),
            );
        });
        ui.add_space(6.0);

        let input = form.input.clone();
        let sha = sha256_hex(&input);
        let md5 = md5_hex(&input);
        let encoded = base64_encode(&input);
        copyable_card(ui, pal, "SHA-256", &sha, false, &mut copy_req);
        ui.add_space(2.0);
        copyable_card(ui, pal, "MD5", &md5, false, &mut copy_req);
        ui.add_space(2.0);
        copyable_card(ui, pal, "BASE64 ENCODE", &encoded, false, &mut copy_req);
        ui.add_space(2.0);
        match base64_decode(&input) {
            Ok(decoded) => {
                let shown = if decoded.is_empty() {
                    "(empty)".to_string()
                } else {
                    decoded
                };
                copyable_card(ui, pal, "BASE64 DECODE", &shown, false, &mut copy_req);
            }
            Err(err) => {
                copyable_card(ui, pal, "BASE64 DECODE", &err, true, &mut copy_req);
            }
        }
        ui.add_space(4.0);
        hint_card(
            ui,
            pal,
            "Hashes and Base64 run entirely on this device. Both are one-way verification/transport encodings — neither is encryption.",
        );
    });

    if let Some(text) = copy_req {
        app.buzz_light();
        app.copy(ui, &text);
    }
}

// ---------------------------------------------------------------------------
// GPA (Bangladesh UGC 4.00 scale, saved semesters, CGPA)
// ---------------------------------------------------------------------------

pub fn gpa_screen(app: &mut RustlyApp, ui: &mut Ui, pal: &Palette) {
    if header_star(app, ui, pal, ToolId::Gpa) {
        return;
    }
    let RustlyApp {
        state, gpa: form, ..
    } = app;
    let mut toast_msg: Option<(String, bool)> = None;

    scroll_body(ui, "gpa_scroll", |ui| {
        // --- Saved semesters & CGPA -----------------------------------------
        section_label(ui, pal, "SAVED SEMESTERS");
        if state.gpa_semesters.is_empty() {
            hint_card(
                ui,
                pal,
                "No saved semesters yet. Add courses below, then save the semester — CGPA is weighted by each semester's credits.",
            );
        } else {
            if let Some(value) = state.cgpa() {
                let total_credits: f64 = state.gpa_semesters.iter().map(|s| s.credits).sum();
                result_hero(
                    ui,
                    pal,
                    "CUMULATIVE GPA",
                    &format!("{value:.2}"),
                    true,
                    &format!(
                        "{} {} · {} credits · 4.00 scale",
                        state.gpa_semesters.len(),
                        if state.gpa_semesters.len() == 1 {
                            "semester"
                        } else {
                            "semesters"
                        },
                        format_number(total_credits, false)
                    ),
                );
                ui.add_space(4.0);
            }
            let mut remove_sem: Option<usize> = None;
            for (i, sem) in state.gpa_semesters.iter().enumerate() {
                card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.set_width((ui.available_width() - 40.0).max(60.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&sem.name)
                                        .font(theme::font_display(15.0))
                                        .color(pal.text),
                                )
                                .truncate(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "GPA {:.2} · {} credits · {} courses",
                                    sem.gpa,
                                    format_number(sem.credits, false),
                                    sem.courses.len()
                                ))
                                .font(theme::font_body(12.0))
                                .color(pal.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if super::icon_button(ui, pal, icons::CLOSE, 36.0, false).clicked() {
                                remove_sem = Some(i);
                            }
                        });
                    });
                });
                ui.add_space(2.0);
            }
            if let Some(i) = remove_sem {
                if i < state.gpa_semesters.len() {
                    state.gpa_semesters.remove(i);
                    let _ = state.save(&crate::storage::state_path());
                }
            }
        }

        // --- Current semester courses ---------------------------------------
        ui.add_space(4.0);
        section_label(ui, pal, "CURRENT SEMESTER");
        if state.gpa_current.is_empty() {
            hint_card(
                ui,
                pal,
                "Add your courses below. Grade points follow the Bangladesh UGC 4.00 scale (A+ = 4.00 … F = 0.00).",
            );
        } else {
            let mut remove_course: Option<usize> = None;
            for (i, course) in state.gpa_current.iter().enumerate() {
                let point = grade_point(&course.grade).unwrap_or(0.0);
                card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.set_width((ui.available_width() - 40.0).max(60.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&course.name)
                                        .font(theme::font_display(15.0))
                                        .color(pal.text),
                                )
                                .truncate(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} credits · Grade {} ({:.2} pts)",
                                    format_number(course.credits, false),
                                    course.grade,
                                    point
                                ))
                                .font(theme::font_body(12.0))
                                .color(pal.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if super::icon_button(ui, pal, icons::CLOSE, 36.0, false).clicked() {
                                remove_course = Some(i);
                            }
                        });
                    });
                });
                ui.add_space(2.0);
            }
            if let Some(i) = remove_course {
                if i < state.gpa_current.len() {
                    state.gpa_current.remove(i);
                    let _ = state.save(&crate::storage::state_path());
                }
            }
        }
        if let Some(value) = gpa(&state.gpa_current) {
            let credits: f64 = state.gpa_current.iter().map(|c| c.credits).sum();
            result_hero(
                ui,
                pal,
                "SEMESTER GPA",
                &format!("{value:.2}"),
                true,
                &format!(
                    "{} courses · {} credits",
                    state.gpa_current.len(),
                    format_number(credits, false)
                ),
            );
        } else {
            result_hero(
                ui,
                pal,
                "SEMESTER GPA",
                "—",
                false,
                "Add at least one course to compute GPA.",
            );
        }

        // --- Add a course ----------------------------------------------------
        ui.add_space(6.0);
        section_label(ui, pal, "ADD COURSE");
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("COURSE NAME")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut form.name,
                "e.g. Data Structures",
                theme::font_body(15.0),
            );
            ui.add_space(8.0);
            labelled_field(ui, pal, "CREDITS", &mut form.credits, "3", 130.0);
            ui.add_space(8.0);
            ui.label(
                RichText::new("GRADE")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(4.0);
            let grade_index = form.grade.min(UGC_GRADES.len().saturating_sub(1));
            let mut new_grade: Option<usize> = None;
            hscroll(ui, "gpa_grades", |ui| {
                for (i, (letter, _, _)) in UGC_GRADES.iter().enumerate() {
                    if chip(ui, pal, letter, i == grade_index).clicked() {
                        new_grade = Some(i);
                    }
                }
            });
            if let Some(i) = new_grade {
                form.grade = i;
            }
            let gi = form.grade.min(UGC_GRADES.len().saturating_sub(1));
            let (letter, point, range) = UGC_GRADES[gi];
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{letter} · {point:.2} grade points · Marks {range}"
                ))
                .font(theme::font_body(12.0))
                .color(pal.muted),
            );
            ui.add_space(10.0);
            let full_w = ui.available_width();
            if primary_button(ui, pal, "Add course", full_w, 46.0).clicked() {
                let credits = parse_number(&form.credits).unwrap_or(0.0);
                if !(credits.is_finite() && credits > 0.0 && credits <= 30.0) {
                    toast_msg = Some(("Enter credits between 0 and 30".to_string(), true));
                } else {
                    let name = if form.name.trim().is_empty() {
                        "Course".to_string()
                    } else {
                        form.name.trim().to_string()
                    };
                    state
                        .gpa_current
                        .push(crate::convert::Course::new(&name, credits, letter));
                    let _ = state.save(&crate::storage::state_path());
                    form.name.clear();
                }
            }
        });

        // --- Save semester ----------------------------------------------------
        ui.add_space(6.0);
        section_label(ui, pal, "SAVE SEMESTER");
        card(ui, pal, |ui| {
            ui.label(
                RichText::new("SEMESTER NAME")
                    .font(theme::font_body(11.0))
                    .color(pal.muted),
            );
            ui.add_space(2.0);
            field_full(
                ui,
                pal,
                &mut state.gpa_semester_name,
                "Semester 1",
                theme::font_body(15.0),
            );
            ui.add_space(8.0);
            let full_w = ui.available_width();
            if primary_button(ui, pal, "Save semester", full_w, 46.0).clicked() {
                match state.save_semester() {
                    Ok(saved) => {
                        let _ = state.save(&crate::storage::state_path());
                        toast_msg = Some((format!("Saved {}", saved.name), false));
                    }
                    Err(err) => {
                        toast_msg = Some((err, true));
                    }
                }
            }
        });

        ui.add_space(4.0);
        hint_card(
            ui,
            pal,
            "Bangladesh UGC 4.00 scale: A+ 4.00 (80–100), A 3.75 (75–79), A− 3.50 (70–74), B+ 3.25 (65–69), B 3.00 (60–64), B− 2.75 (55–59), C+ 2.50 (50–54), C 2.25 (45–49), D 2.00 (40–44), F 0.00 (below 40).",
        );
    });

    if let Some((msg, err)) = toast_msg {
        app.toast_now(ui, &msg, err);
        if !err {
            app.buzz_light();
        }
    }
}

#[allow(dead_code)]
fn _keep_imports(_: FontId, _: Response) {}
