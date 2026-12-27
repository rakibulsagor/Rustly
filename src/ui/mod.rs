//! egui UI: application state, navigation, shared Stitch components and screen dispatch.

pub mod calculator;
pub mod converter;
pub mod settings;
pub mod tools;
pub mod units;

use crate::platform::{self, Haptic};
use crate::storage::AppState;
use crate::theme::{self, icons, Palette, Theme};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Order, Rect, Response, RichText,
    Sense, Ui, Vec2,
};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Screens & tools
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolId {
    Currency,
    Length,
    Mass,
    Area,
    Time,
    Data,
    Discount,
    Volume,
    NumeralSystem,
    Speed,
    Temperature,
    Bmi,
    Land,
    Emi,
    Gpa,
    Programmer,
    Subnet,
    BillSplit,
    HashBase64,
    CashCounter,
    Words,
    Zakat,
    StepSolver,
    PasswordEntropy,
}

impl ToolId {
    /// Order used by the Converter grid (matches the Stitch reference).
    pub const ALL: [ToolId; 24] = [
        ToolId::Currency,
        ToolId::Length,
        ToolId::Mass,
        ToolId::Area,
        ToolId::Time,
        ToolId::Data,
        ToolId::Discount,
        ToolId::Volume,
        ToolId::NumeralSystem,
        ToolId::Speed,
        ToolId::Temperature,
        ToolId::Bmi,
        ToolId::Land,
        ToolId::Emi,
        ToolId::Gpa,
        ToolId::Programmer,
        ToolId::Subnet,
        ToolId::BillSplit,
        ToolId::HashBase64,
        ToolId::CashCounter,
        ToolId::Words,
        ToolId::Zakat,
        ToolId::StepSolver,
        ToolId::PasswordEntropy,
    ];

    /// Stable key persisted in favorites and used across navigation.
    pub fn id(self) -> &'static str {
        match self {
            ToolId::Currency => "currency",
            ToolId::Length => "length",
            ToolId::Mass => "mass",
            ToolId::Area => "area",
            ToolId::Time => "time",
            ToolId::Data => "data",
            ToolId::Discount => "discount",
            ToolId::Volume => "volume",
            ToolId::NumeralSystem => "numeral",
            ToolId::Speed => "speed",
            ToolId::Temperature => "temperature",
            ToolId::Bmi => "bmi",
            ToolId::Land => "land",
            ToolId::Emi => "emi",
            ToolId::Gpa => "gpa",
            ToolId::Programmer => "programmer",
            ToolId::Subnet => "subnet",
            ToolId::BillSplit => "bill_split",
            ToolId::HashBase64 => "hash",
            ToolId::CashCounter => "cash",
            ToolId::Words => "words",
            ToolId::Zakat => "zakat",
            ToolId::StepSolver => "steps",
            ToolId::PasswordEntropy => "password",
        }
    }

    pub fn from_id(id: &str) -> Option<ToolId> {
        ToolId::ALL.iter().copied().find(|t| t.id() == id)
    }

    /// Title shown in the screen header.
    pub fn title(self) -> &'static str {
        match self {
            ToolId::Currency => "Currency",
            ToolId::Length => "Length",
            ToolId::Mass => "Mass",
            ToolId::Area => "Area",
            ToolId::Time => "Time",
            ToolId::Data => "Data",
            ToolId::Discount => "Discount",
            ToolId::Volume => "Volume",
            ToolId::NumeralSystem => "Numeral System",
            ToolId::Speed => "Speed",
            ToolId::Temperature => "Temperature",
            ToolId::Bmi => "BMI",
            ToolId::Land => "Land",
            ToolId::Emi => "EMI",
            ToolId::Gpa => "GPA",
            ToolId::Programmer => "Programmer",
            ToolId::Subnet => "Subnet",
            ToolId::BillSplit => "Bill Split",
            ToolId::HashBase64 => "Hash & Base64",
            ToolId::CashCounter => "Cash Counter",
            ToolId::Words => "Amount in Words",
            ToolId::Zakat => "Zakat",
            ToolId::StepSolver => "Step Solver",
            ToolId::PasswordEntropy => "Password Entropy",
        }
    }

    /// Label under the icon in the Converter grid.
    pub fn grid_label(self) -> &'static str {
        match self {
            ToolId::NumeralSystem => "Numeral system",
            ToolId::HashBase64 => "Hash/Base64",
            ToolId::CashCounter => "Cash counter",
            ToolId::Words => "Words",
            ToolId::StepSolver => "Step solver",
            ToolId::PasswordEntropy => "Password",
            ToolId::BillSplit => "Bill split",
            other => other.title(),
        }
    }

    /// Compact label used in the Favorites row.
    pub fn short_label(self) -> &'static str {
        match self {
            ToolId::Temperature => "Temp",
            ToolId::NumeralSystem => "Numeral",
            ToolId::Programmer => "Prog",
            ToolId::BillSplit => "Bill",
            ToolId::HashBase64 => "Hash",
            ToolId::CashCounter => "Cash",
            ToolId::StepSolver => "Steps",
            ToolId::PasswordEntropy => "Pass",
            other => other.title(),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            ToolId::Currency => icons::CURRENCY_EXCHANGE,
            ToolId::Length => icons::STRAIGHTEN,
            ToolId::Mass => icons::SCALE,
            ToolId::Area => icons::SQUARE_FOOT,
            ToolId::Time => icons::SCHEDULE,
            ToolId::Data => icons::DATABASE,
            ToolId::Discount => icons::SELL,
            ToolId::Volume => icons::VOLUME,
            ToolId::NumeralSystem => icons::NUMBERS,
            ToolId::Speed => icons::SPEED,
            ToolId::Temperature => icons::THERMOSTAT,
            ToolId::Bmi => icons::MONITOR_WEIGHT,
            ToolId::Land => icons::LANDSCAPE,
            ToolId::Emi => icons::ACCOUNT_BALANCE,
            ToolId::Gpa => icons::SCHOOL,
            ToolId::Programmer => icons::CODE,
            ToolId::Subnet => icons::LAN,
            ToolId::BillSplit => icons::RECEIPT_LONG,
            ToolId::HashBase64 => icons::ENHANCED_ENCRYPTION,
            ToolId::CashCounter => icons::PAYMENTS,
            ToolId::Words => icons::SPELLCHECK,
            ToolId::Zakat => icons::VOLUNTEER_ACTIVISM,
            ToolId::StepSolver => icons::FUNCTIONS,
            ToolId::PasswordEntropy => icons::PASSWORD,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Calculator,
    History,
    Converter,
    Settings,
    Tool(ToolId),
}

// ---------------------------------------------------------------------------
// Per-screen form state (kept in memory only unless persisted in AppState)
// ---------------------------------------------------------------------------

pub struct CalcState {
    pub input: String,
    pub last_expr: Option<String>,
    pub just_evaluated: bool,
    pub scientific: bool,
    pub second: bool,
    pub deg: bool,
    pub error: Option<String>,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            input: String::new(),
            last_expr: None,
            just_evaluated: false,
            scientific: false,
            second: false,
            deg: true,
            error: None,
        }
    }
}

pub struct UnitState {
    pub value: String,
    pub from: usize,
    pub to: usize,
}

impl Default for UnitState {
    fn default() -> Self {
        Self {
            value: "1".to_string(),
            from: 0,
            to: 1,
        }
    }
}

pub struct CurrencyState {
    pub amount: String,
    pub from: usize,
    pub to: usize,
    pub show_rates: bool,
    pub rate_bufs: HashMap<String, String>,
}

impl Default for CurrencyState {
    fn default() -> Self {
        Self {
            amount: "100".to_string(),
            from: 1, // USD
            to: 0,   // BDT
            show_rates: false,
            rate_bufs: HashMap::new(),
        }
    }
}

pub struct DiscountState {
    pub price: String,
    pub percent: String,
}

impl Default for DiscountState {
    fn default() -> Self {
        Self {
            price: "2499".to_string(),
            percent: "25".to_string(),
        }
    }
}

pub struct EmiState {
    pub principal: String,
    pub rate: String,
    pub months: String,
}

impl Default for EmiState {
    fn default() -> Self {
        Self {
            principal: "1000000".to_string(),
            rate: "10".to_string(),
            months: "60".to_string(),
        }
    }
}

pub struct BillState {
    pub total: String,
    pub people: String,
    pub tip: String,
}

impl Default for BillState {
    fn default() -> Self {
        Self {
            total: "148".to_string(),
            people: "4".to_string(),
            tip: "15".to_string(),
        }
    }
}

pub struct BmiState {
    pub weight: String,
    pub height: String,
}

impl Default for BmiState {
    fn default() -> Self {
        Self {
            weight: "72".to_string(),
            height: "175".to_string(),
        }
    }
}

pub struct LandState {
    pub value: String,
    pub from: usize,
    pub to: usize,
    pub katha: String,
    pub bigha_katha: String,
    pub decimal: String,
}

impl Default for LandState {
    fn default() -> Self {
        let cfg = crate::convert::LandConfig::default();
        Self {
            value: "1".to_string(),
            from: 1,
            to: 3,
            katha: format!("{}", cfg.katha_sqft),
            bigha_katha: format!("{}", cfg.bigha_katha),
            decimal: format!("{}", cfg.decimal_sqft),
        }
    }
}

pub struct NumeralState {
    pub input: String,
    pub from_base: u32,
    pub to_base: u32,
}

impl Default for NumeralState {
    fn default() -> Self {
        Self {
            input: "255".to_string(),
            from_base: 10,
            to_base: 16,
        }
    }
}

pub struct ProgrammerState {
    pub expr: String,
    pub base: u32,
}

impl Default for ProgrammerState {
    fn default() -> Self {
        Self {
            expr: "FF".to_string(),
            base: 16,
        }
    }
}

pub struct SubnetState {
    pub input: String,
}

impl Default for SubnetState {
    fn default() -> Self {
        Self {
            input: "192.168.1.42/24".to_string(),
        }
    }
}

pub struct HashState {
    pub input: String,
}

impl Default for HashState {
    fn default() -> Self {
        Self {
            input: "rustly".to_string(),
        }
    }
}

pub struct CashState {
    pub counts: [u32; 10],
}

impl Default for CashState {
    fn default() -> Self {
        Self { counts: [0; 10] }
    }
}

pub struct WordsState {
    pub input: String,
    pub lakh: bool,
    pub committed: bool,
}

impl Default for WordsState {
    fn default() -> Self {
        Self {
            input: String::new(),
            lakh: true,
            committed: false,
        }
    }
}

pub struct ZakatState {
    pub cash: String,
    pub gold: String,
    pub silver: String,
    pub business: String,
    pub debts: String,
    pub nisab: String,
}

impl Default for ZakatState {
    fn default() -> Self {
        Self {
            cash: "240000".to_string(),
            gold: "180000".to_string(),
            silver: "45000".to_string(),
            business: "320000".to_string(),
            debts: "60000".to_string(),
            nisab: "85000".to_string(),
        }
    }
}

pub struct StepState {
    pub input: String,
}

impl Default for StepState {
    fn default() -> Self {
        Self {
            input: "12,450 × 1.18 + 320 ÷ 4".to_string(),
        }
    }
}

pub struct PasswordState {
    pub input: String,
    pub show: bool,
    pub guesses: String,
}

pub struct GpaForm {
    pub name: String,
    pub credits: String,
    pub grade: usize,
}

impl Default for GpaForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            credits: "3".to_string(),
            grade: 0,
        }
    }
}

pub struct Toast {
    pub msg: String,
    pub at: f64,
    pub error: bool,
}

// ---------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------

pub struct RustlyApp {
    pub state: AppState,
    pub theme: Theme,
    pub applied_theme: Option<Theme>,
    pub screen: Screen,
    pub stack: Vec<Screen>,
    pub toast: Option<Toast>,
    pub calc: CalcState,
    pub currency: CurrencyState,
    pub units: HashMap<ToolId, UnitState>,
    pub discount: DiscountState,
    pub emi: EmiState,
    pub bill: BillState,
    pub bmi: BmiState,
    pub land: LandState,
    pub numeral: NumeralState,
    pub programmer: ProgrammerState,
    pub subnet: SubnetState,
    pub hash: HashState,
    pub cash: CashState,
    pub words: WordsState,
    pub zakat: ZakatState,
    pub steps: StepState,
    pub password: PasswordState,
    pub gpa: GpaForm,
}

impl RustlyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        Self::from_state(AppState::load(&crate::storage::state_path()))
    }

    /// Build the app around an already loaded state (also used by tests).
    pub fn from_state(state: AppState) -> Self {
        let theme = Theme::new(state.dark, state.accent);
        let mut words = WordsState::default();
        words.lakh = state.lakh_crore;
        let password = PasswordState {
            input: String::new(),
            show: false,
            guesses: format!("{}", state.password_guesses),
        };
        let mut gpa = GpaForm::default();
        gpa.name = String::new();
        Self {
            state,
            theme,
            applied_theme: None,
            screen: Screen::Calculator,
            stack: Vec::new(),
            toast: None,
            calc: CalcState::default(),
            currency: CurrencyState::default(),
            units: HashMap::new(),
            discount: DiscountState::default(),
            emi: EmiState::default(),
            bill: BillState::default(),
            bmi: BmiState::default(),
            land: LandState::default(),
            numeral: NumeralState::default(),
            programmer: ProgrammerState::default(),
            subnet: SubnetState::default(),
            hash: HashState::default(),
            cash: CashState::default(),
            words,
            zakat: ZakatState::default(),
            steps: StepState::default(),
            password,
            gpa,
        }
    }

    pub fn unit_state(&mut self, tool: ToolId) -> &mut UnitState {
        self.units.entry(tool).or_default()
    }

    pub fn buzz(&self, kind: Haptic) {
        if self.state.haptics {
            platform::haptic(kind);
        }
    }

    pub fn buzz_light(&self) {
        self.buzz(Haptic::Light);
    }

    pub fn persist(&self) {
        let _ = self.state.save(&crate::storage::state_path());
    }

    pub fn toast_now(&mut self, ui: &Ui, msg: &str, error: bool) {
        let at = ui.input(|i| i.time);
        self.toast = Some(Toast {
            msg: msg.to_string(),
            at,
            error,
        });
    }

    /// Copy text to the Android clipboard (JNI) and the egui clipboard (desktop).
    pub fn copy(&mut self, ui: &Ui, text: &str) {
        platform::copy_text(text);
        #[cfg(not(target_os = "android"))]
        {
            ui.ctx().copy_text(text.to_string());
        }
        self.toast_now(ui, "Copied to clipboard", false);
    }

    /// Open a tool screen, remembering where Back should return to.
    pub fn open_tool(&mut self, tool: ToolId, ctx: &egui::Context) {
        self.stack.push(self.screen);
        self.screen = Screen::Tool(tool);
        ctx.request_repaint();
    }

    pub fn push_screen(&mut self, screen: Screen, ctx: &egui::Context) {
        self.stack.push(self.screen);
        self.screen = screen;
        ctx.request_repaint();
    }

    pub fn back(&mut self, ctx: &egui::Context) {
        self.screen = self.stack.pop().unwrap_or(Screen::Calculator);
        ctx.request_repaint();
    }

    pub fn go_tab(&mut self, screen: Screen) {
        self.stack.clear();
        self.screen = screen;
    }

    pub fn toggle_favorite(&mut self, tool: ToolId, ui: &Ui) {
        self.buzz_light();
        let now_fav = self.state.toggle_favorite(tool.id());
        self.persist();
        self.toast_now(
            ui,
            if now_fav {
                "Added to favorites"
            } else {
                "Removed from favorites"
            },
            false,
        );
    }

    pub fn set_theme(&mut self) {
        self.theme = Theme::new(self.state.dark, self.state.accent);
    }

    fn show_toast(&mut self, ctx: &egui::Context, pal: &Palette) {
        let now = ctx.input(|i| i.time);
        let Some(toast) = &self.toast else { return };
        if now - toast.at > 2.0 {
            self.toast = None;
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            egui::Id::unique("rustly_toast"),
        ));
        let font = theme::font_body(14.0);
        let bg = if toast.error { pal.danger } else { pal.key };
        let fg = Color32::WHITE;
        let galley = painter.layout_no_wrap(toast.msg.clone(), font, fg);
        let size = galley.size();
        let area = ctx.input(|i| i.content_rect());
        let w = size.x + 36.0;
        let h = size.y + 22.0;
        let rect = Rect::from_center_size(
            egui::pos2(area.center().x, area.bottom() - 84.0),
            Vec2::new(w, h),
        );
        painter.rect_filled(rect, h / 2.0, bg);
        painter.galley(
            egui::pos2(
                rect.center().x - size.x / 2.0,
                rect.center().y - size.y / 2.0,
            ),
            galley,
            fg,
        );
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }

    fn dispatch(&mut self, ui: &mut Ui, pal: &Palette) {
        match self.screen {
            Screen::Calculator => calculator::calculator_screen(self, ui, pal),
            Screen::History => calculator::history_screen(self, ui, pal),
            Screen::Converter => converter::converter_screen(self, ui, pal),
            Screen::Settings => settings::settings_screen(self, ui, pal),
            Screen::Tool(tool) => match tool {
                ToolId::Currency => units::currency_screen(self, ui, pal),
                ToolId::Length
                | ToolId::Mass
                | ToolId::Area
                | ToolId::Time
                | ToolId::Data
                | ToolId::Volume
                | ToolId::Speed
                | ToolId::Temperature => units::unit_screen(self, ui, pal, tool),
                ToolId::Discount => units::discount_screen(self, ui, pal),
                ToolId::NumeralSystem => units::numeral_screen(self, ui, pal),
                ToolId::Programmer => units::programmer_screen(self, ui, pal),
                ToolId::Subnet => units::subnet_screen(self, ui, pal),
                ToolId::BillSplit => units::bill_split_screen(self, ui, pal),
                ToolId::HashBase64 => units::hash_screen(self, ui, pal),
                ToolId::Gpa => units::gpa_screen(self, ui, pal),
                ToolId::Land => units::land_screen(self, ui, pal),
                ToolId::Emi => units::emi_screen(self, ui, pal),
                ToolId::Bmi => units::bmi_screen(self, ui, pal),
                ToolId::CashCounter
                | ToolId::Words
                | ToolId::Zakat
                | ToolId::StepSolver
                | ToolId::PasswordEntropy => tools::tool_screen(self, ui, pal, tool),
            },
        }
    }
}

impl eframe::App for RustlyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let pal = self.theme.palette();
        if self.applied_theme != Some(self.theme) {
            theme::apply_style(ui.ctx(), self.theme);
            self.applied_theme = Some(self.theme);
        }
        let insets = ui.ctx().input(|i| i.safe_area_insets()).0;
        let top_pad = insets.top.max(0.0) + 12.0;
        let bottom_pad = insets.bottom.max(0.0) + 10.0;
        let left_pad = insets.left.max(0.0) + 16.0;
        let right_pad = insets.right.max(0.0) + 16.0;

        egui::Frame::new()
            .fill(pal.bg)
            .inner_margin(Margin {
                left: left_pad.round().clamp(0.0, 120.0) as i8,
                right: right_pad.round().clamp(0.0, 120.0) as i8,
                top: top_pad.round().clamp(0.0, 120.0) as i8,
                bottom: 0,
            })
            .show(ui, |ui| {
                let avail = ui.available_size();
                let content_h = (avail.y - bottom_pad).max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(avail.x, content_h),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_min_width(avail.x);
                        ui.set_max_width(avail.x);
                        ui.set_min_height(content_h);
                        self.dispatch(ui, &pal);
                    },
                );
            });

        self.show_toast(ui.ctx(), &pal);
    }
}

// ---------------------------------------------------------------------------
// Shared Stitch components
// ---------------------------------------------------------------------------

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn text_w(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x
}

pub fn card_frame(pal: &Palette) -> Frame {
    Frame::new()
        .fill(pal.card)
        .corner_radius(theme::RADIUS)
        .inner_margin(Margin::same(16))
}

/// A full-width rounded card.
pub fn card<R>(ui: &mut Ui, pal: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame(pal)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn section_label(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(text)
            .font(theme::font_body(11.0))
            .color(pal.muted),
    );
    ui.add_space(2.0);
}

pub fn icon_button(ui: &mut Ui, pal: &Palette, icon: &str, size: f32, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let bg = if active {
        pal.accent
    } else if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        pal.key
    } else {
        pal.card
    };
    let fg = if active { pal.on_accent } else { pal.text };
    ui.painter().rect_filled(rect, size / 2.0, bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        theme::font_icon((size * 0.52).round()),
        fg,
    );
    resp
}

/// Header with a circular Back button, display title and optional trailing controls.
/// Returns true when Back was tapped.
pub fn header(ui: &mut Ui, pal: &Palette, title: &str, trailing: impl FnOnce(&mut Ui)) -> bool {
    let mut back = false;
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        if icon_button(ui, pal, icons::ARROW_BACK, 44.0, false).clicked() {
            back = true;
        }
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .font(theme::font_display(21.0))
                    .color(pal.text),
            )
            .truncate(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            trailing(ui);
        });
    });
    ui.add_space(6.0);
    back
}

pub fn star_button(ui: &mut Ui, pal: &Palette, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        pal.key
    } else {
        pal.card
    };
    ui.painter().rect_filled(rect, 22.0, bg);
    let fg = if active { pal.accent } else { pal.muted };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icons::STAR,
        theme::font_icon(22.0),
        fg,
    );
    resp
}

/// Standard tool header with Back, title and a favorite star.
/// Returns (back_clicked, star_clicked).
pub fn tool_header(ui: &mut Ui, pal: &Palette, tool: ToolId, active: bool) -> (bool, bool) {
    let mut star = false;
    let back = header(ui, pal, tool.title(), |ui| {
        if star_button(ui, pal, active).clicked() {
            star = true;
        }
    });
    (back, star)
}

pub fn key(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    width: f32,
    height: f32,
    style: KeyStyle,
    font_size: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let (bg, fg) = match style {
        KeyStyle::Num => (
            if resp.is_pointer_button_down_on() {
                pal.key_pressed
            } else {
                pal.key
            },
            pal.text,
        ),
        KeyStyle::Func => (
            if resp.is_pointer_button_down_on() {
                pal.key_pressed
            } else {
                pal.card
            },
            pal.text,
        ),
        KeyStyle::Op => (
            if resp.is_pointer_button_down_on() {
                pal.accent_pressed
            } else {
                pal.accent
            },
            pal.on_accent,
        ),
    };
    let radius = (height * 0.32).min(18.0);
    ui.painter().rect_filled(rect, radius, bg);
    let single = label.chars().count() == 1;
    let pua = label
        .chars()
        .next()
        .map(|c| ('\u{e000}'..='\u{f8ff}').contains(&c))
        .unwrap_or(false);
    if single && pua {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            theme::font_icon(font_size + 2.0),
            fg,
        );
    } else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            theme::font_display(font_size),
            fg,
        );
    }
    resp
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStyle {
    Num,
    Func,
    Op,
}

pub fn chip(ui: &mut Ui, pal: &Palette, label: &str, selected: bool) -> Response {
    let font = theme::font_body(13.0);
    let w = text_w(ui, label, &font) + 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let bg = if selected {
        pal.accent
    } else if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        theme::mix(pal.key, pal.text, 0.08)
    } else {
        pal.key
    };
    let fg = if selected { pal.on_accent } else { pal.text };
    ui.painter().rect_filled(rect, 17.0, bg);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font, fg);
    resp
}

pub fn pill(ui: &mut Ui, pal: &Palette, label: &str, emphasized: bool) -> Response {
    let font = theme::font_body(13.0);
    let w = text_w(ui, label, &font) + 30.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
    let (bg, fg) = if emphasized {
        (
            if resp.is_pointer_button_down_on() {
                pal.accent_pressed
            } else {
                pal.accent
            },
            pal.on_accent,
        )
    } else {
        (
            if resp.is_pointer_button_down_on() {
                pal.key_pressed
            } else if resp.hovered() {
                theme::mix(pal.key, pal.text, 0.08)
            } else {
                pal.key
            },
            pal.text,
        )
    };
    ui.painter().rect_filled(rect, 18.0, bg);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font, fg);
    resp
}

/// Wide filled action button (Save, Add, Confirm...).
pub fn primary_button(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    width: f32,
    height: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        pal.accent_pressed
    } else {
        pal.accent
    };
    ui.painter().rect_filled(rect, 16.0, bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font_display(15.0),
        pal.on_accent,
    );
    resp
}

/// Rounded dark pill with an accent icon and label (Favorites row).
pub fn fav_pill(ui: &mut Ui, pal: &Palette, icon: &str, label: &str) -> Response {
    let font = theme::font_body(13.0);
    let w = text_w(ui, label, &font) + 62.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        pal.key_pressed
    } else if resp.hovered() {
        pal.key
    } else {
        pal.card
    };
    ui.painter().rect_filled(rect, 20.0, bg);
    ui.painter().text(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        Align2::CENTER_CENTER,
        icon,
        theme::font_icon(18.0),
        pal.accent,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        pal.text,
    );
    resp
}

/// Styled text field. `width` is the editable width; callers usually pass the
/// available width minus the 24px horizontal padding of the field frame.
pub fn field(
    ui: &mut Ui,
    pal: &Palette,
    buf: &mut String,
    hint: &str,
    font: FontId,
    width: f32,
) -> Response {
    let width = width.max(32.0);
    Frame::new()
        .fill(pal.field)
        .corner_radius(14.0)
        .inner_margin(Margin::symmetric(12, 11))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(buf)
                    .font(font)
                    .text_color(pal.text)
                    .hint_text(hint)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .desired_width(width),
            )
        })
        .inner
}

/// Field padded to match a full-width card row.
pub fn field_full(
    ui: &mut Ui,
    pal: &Palette,
    buf: &mut String,
    hint: &str,
    font: FontId,
) -> Response {
    let w = (ui.available_width() - 24.0).max(32.0);
    field(ui, pal, buf, hint, font, w)
}

/// A labelled input row: small muted label above a styled field.
pub fn labelled_field(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    buf: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.label(
            RichText::new(label)
                .font(theme::font_body(11.5))
                .color(pal.muted),
        );
        field(ui, pal, buf, hint, theme::font_body(15.0), width - 24.0)
    })
    .inner
}

pub fn result_hero(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    value: &str,
    accent: bool,
    footnote: &str,
) {
    card(ui, pal, |ui| {
        ui.label(
            RichText::new(label)
                .font(theme::font_body(11.5))
                .color(pal.muted),
        );
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .font(theme::font_display(30.0))
                    .color(if accent { pal.accent } else { pal.text }),
            )
            .truncate(),
        );
        if !footnote.is_empty() {
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new(footnote)
                        .font(theme::font_body(12.5))
                        .color(pal.muted),
                )
                .wrap(),
            );
        }
    });
}

/// A horizontal, scrollable row of pills/chips.
pub fn hscroll(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::horizontal()
        .id_salt(id)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                add(ui);
            });
        });
}

/// Long-press detection result for a widget.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tap {
    pub clicked: bool,
    pub long: bool,
    pub down: bool,
}

/// Distinguish a tap from a long press (hold_secs while the pointer stays down).
pub fn tap(ui: &Ui, resp: &Response, hold_secs: f64) -> Tap {
    let id = resp.id.with("lp");
    let fired_id = id.with("fired");
    let now = ui.input(|i| i.time);
    let down = resp.is_pointer_button_down_on();
    let mut out = Tap {
        clicked: resp.clicked(),
        long: false,
        down,
    };
    ui.memory_mut(|m| {
        if down {
            let start = match m.data.get_temp::<f64>(id) {
                Some(s) => s,
                None => {
                    m.data.insert_temp(id, now);
                    now
                }
            };
            let fired = m.data.get_temp::<bool>(fired_id).unwrap_or(false);
            if fired {
                out.clicked = false;
            } else if now - start >= hold_secs {
                m.data.insert_temp(fired_id, true);
                out.long = true;
                out.clicked = false;
            }
        } else {
            let fired = m.data.get_temp::<bool>(fired_id).unwrap_or(false);
            if fired {
                out.clicked = false;
            }
            m.data.remove::<f64>(id);
            m.data.remove::<bool>(fired_id);
        }
    });
    out
}

pub fn hero_value_font(value: &str, max_width: f32, size: f32) -> FontId {
    let approx = value.chars().count() as f32 * size * 0.56;
    if approx > max_width && approx > 0.0 {
        theme::font_display((size * max_width / approx).max(15.0))
    } else {
        theme::font_display(size)
    }
}

pub fn hline(ui: &mut Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, pal.border);
}

fn segment(ui: &mut Ui, pal: &Palette, label: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(94.0, 36.0), Sense::click());
    if active {
        ui.painter().rect_filled(rect, 18.0, pal.accent);
    }
    let color = if active { pal.on_accent } else { pal.muted };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font_display(14.5),
        color,
    );
    resp
}

/// Header used by Calculator & Converter: logo tile, Calculator/Converter
/// segmented switch and the settings menu button.
pub fn top_switcher(ui: &mut Ui, pal: &Palette, active: Screen) -> Option<Screen> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
        ui.painter().rect_filled(rect, 13.0, pal.accent);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icons::CALCULATE,
            theme::font_icon(26.0),
            pal.on_accent,
        );
        Frame::new()
            .fill(pal.card)
            .corner_radius(24.0)
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if segment(ui, pal, "Calculator", active == Screen::Calculator).clicked() {
                    action = Some(Screen::Calculator);
                }
                if segment(ui, pal, "Converter", active == Screen::Converter).clicked() {
                    action = Some(Screen::Converter);
                }
            });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, pal, icons::MENU, 44.0, false).clicked() {
                action = Some(Screen::Settings);
            }
        });
    });
    ui.add_space(6.0);
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2, RawInput, Rect};

    fn render_frame(app: &mut RustlyApp, ctx: &egui::Context) {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(380.0, 820.0))),
            ..Default::default()
        };
        let pal = app.theme.palette();
        let output = ctx.run_ui(raw, |ui| {
            ui.set_width(380.0);
            app.dispatch(ui, &pal);
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn every_screen_renders_headlessly_in_both_themes() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        for dark in [true, false] {
            let mut state = AppState::default();
            state.dark = dark;
            let accent = state.accent;
            let mut app = RustlyApp::from_state(state);
            app.theme = Theme::new(dark, accent);
            crate::theme::apply_style(&ctx, app.theme);

            for screen in [
                Screen::Calculator,
                Screen::History,
                Screen::Converter,
                Screen::Settings,
            ] {
                app.screen = screen;
                render_frame(&mut app, &ctx);
                render_frame(&mut app, &ctx);
            }
            for tool in ToolId::ALL {
                app.screen = Screen::Tool(tool);
                render_frame(&mut app, &ctx);
                render_frame(&mut app, &ctx);
            }
        }
    }

    fn collect_text(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                out.push_str(&t.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect_text(s, out);
                }
            }
            _ => {}
        }
    }

    /// Run a screen and return all text painted in its last of two frames.
    fn screen_text(app: &mut RustlyApp, ctx: &egui::Context, screen: Screen) -> String {
        app.screen = screen;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(380.0, 820.0))),
            ..Default::default()
        };
        let pal = app.theme.palette();
        let first = ctx.run_ui(raw.clone(), |ui| {
            ui.set_width(380.0);
            app.dispatch(ui, &pal);
        });
        first.drop_without_applying_deltas();
        let output = ctx.run_ui(raw, |ui| {
            ui.set_width(380.0);
            app.dispatch(ui, &pal);
        });
        let mut text = String::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut text);
        }
        output.drop_without_applying_deltas();
        text
    }

    #[test]
    fn key_screens_render_expected_content() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let mut app = RustlyApp::from_state(AppState::default());

        // Calculator: live preview of the typed expression.
        app.calc.input = "12,450 × 1.18 + 320".to_string();
        let text = screen_text(&mut app, &ctx, Screen::Calculator);
        for needle in ["12,450 × 1.18 + 320", "15,011", "Scientific"] {
            assert!(text.contains(needle), "calculator missing {needle:?}");
        }

        // History: empty state, then Today/Yesterday grouping.
        let text = screen_text(&mut app, &ctx, Screen::History);
        assert!(
            text.contains("No calculations yet"),
            "history empty state missing"
        );
        let now = unix_now();
        app.state.history.push(crate::storage::HistoryEntry {
            expression: "2 + 3".to_string(),
            result: "5".to_string(),
            value: 5.0,
            timestamp: now,
        });
        app.state.history.push(crate::storage::HistoryEntry {
            expression: "9 × 9".to_string(),
            result: "81".to_string(),
            value: 81.0,
            timestamp: now.saturating_sub(90_000),
        });
        let text = screen_text(&mut app, &ctx, Screen::History);
        for needle in ["TODAY", "YESTERDAY", "2 + 3", "81"] {
            assert!(text.contains(needle), "history missing {needle:?}");
        }

        // Converter grid.
        let text = screen_text(&mut app, &ctx, Screen::Converter);
        for needle in ["FAVORITES", "ALL TOOLS", "Currency", "Zakat"] {
            assert!(text.contains(needle), "converter missing {needle:?}");
        }

        // Settings.
        let text = screen_text(&mut app, &ctx, Screen::Settings);
        for needle in ["Rustly", "v1.0.0", "APPEARANCE", "Theme"] {
            assert!(text.contains(needle), "settings missing {needle:?}");
        }

        // Cash counter: 10 × 1000 notes → 10,000 BDT.
        app.cash.counts[0] = 10;
        let text = screen_text(&mut app, &ctx, Screen::Tool(ToolId::CashCounter));
        for needle in ["Cash Counter", "Grand total", "Total notes", "10,000 BDT"] {
            assert!(text.contains(needle), "cash counter missing {needle:?}");
        }

        // Amount in words: the design example.
        app.words.input = "125450.75".to_string();
        let text = screen_text(&mut app, &ctx, Screen::Tool(ToolId::Words));
        for needle in [
            "In words",
            "One Lakh Twenty-Five Thousand Four Hundred Fifty Taka and Seventy-Five Paisa",
            "International",
        ] {
            assert!(text.contains(needle), "words missing {needle:?}");
        }

        // Zakat: design defaults → net 725,000, due 18,125.
        let text = screen_text(&mut app, &ctx, Screen::Tool(ToolId::Zakat));
        for needle in [
            "Zakat due (2.5%)",
            "Eligible",
            "18,125",
            "7,25,000 BDT",
            "Net assets",
            "NISAB THRESHOLD",
        ] {
            assert!(text.contains(needle), "zakat missing {needle:?}");
        }

        // Step solver: default design expression resolves step by step.
        let text = screen_text(&mut app, &ctx, Screen::Tool(ToolId::StepSolver));
        for needle in [
            "Final result",
            "14,771",
            "12,450 × 1.18 = 14,691",
            "14,691 + 80",
        ] {
            assert!(text.contains(needle), "step solver missing {needle:?}");
        }

        // Password entropy: design example is "Strong" with 92.0 bits.
        app.password.input = "Tr0ub4dor&3!x9".to_string();
        let text = screen_text(&mut app, &ctx, Screen::Tool(ToolId::PasswordEntropy));
        for needle in ["Strength", "Strong", "92.0 bits", "Not saved or logged"] {
            assert!(text.contains(needle), "password missing {needle:?}");
        }
    }

    #[test]
    fn narrow_screen_renders_without_panicking() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let mut app = RustlyApp::from_state(AppState::default());
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 560.0))),
            ..Default::default()
        };
        for tool in ToolId::ALL {
            app.screen = Screen::Tool(tool);
            let pal = app.theme.palette();
            let output = ctx.run_ui(raw.clone(), |ui| {
                ui.set_width(320.0);
                app.dispatch(ui, &pal);
            });
            output.drop_without_applying_deltas();
        }
    }
}
