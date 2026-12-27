//! Rustly — a purely Rust calculator & converter for Android (and desktop).
//!
//! The library crate holds every piece the UI needs so the whole app can be
//! built and unit-tested on the host:
//!
//! * [`convert`] — calculator evaluator, step solver, all unit/tool math.
//! * [`storage`] — persisted settings, history, favorites, GPA semesters.
//! * [`theme`] — Stitch design system, colours, fonts, icon codepoints.
//! * [`platform`] — storage directory, clipboard and haptics shims.
//! * [`ui`] — egui screens built on top of the above.

pub mod convert;
pub mod platform;
pub mod storage;
pub mod theme;
pub mod ui;

// Re-export the evaluator so callers (and tests) can use `rustly::evaluate`.
pub use convert::{
    amount_in_words, base64_decode, base64_encode, bmi, bmi_category, convert_currency,
    convert_temperature, convert_units, discount, emi, evaluate, evaluate_lakh, format_fixed,
    format_number, gpa, md5_hex, password_entropy_bits, sha256_hex, solve_steps, subnet_info,
    zakat, EvalError, SolveStep,
};

/// Android entry point loaded by the NativeActivity.
#[cfg(target_os = "android")]
#[no_mangle]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    platform::android_init(app.clone());
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Rustly",
        options,
        Box::new(|cc| Ok(Box::new(ui::RustlyApp::new(cc)))),
    );
}
