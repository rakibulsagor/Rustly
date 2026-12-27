//! Persistent app state (settings, favorites, history, saved semesters).
//! The state is a single JSON document written atomically.

use crate::convert::{cgpa, gpa, Course, LandConfig, SavedSemester, DEFAULT_USD_BDT};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const STATE_FILE_NAME: &str = "state.json";
pub const HISTORY_LIMIT: usize = 200;
pub const DEFAULT_ACCENT: [u8; 3] = [0xFF, 0x8A, 0x00];
pub const DEFAULT_GUESSES_PER_SECOND: f64 = 10_000_000_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
    pub value: f64,
    pub timestamp: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub dark: bool,
    pub accent: [u8; 3],
    pub haptics: bool,
    pub lakh_crore: bool,
    pub favorites: Vec<String>,
    pub history: Vec<HistoryEntry>,
    pub currency_rates: BTreeMap<String, f64>,
    pub land: LandConfig,
    pub gpa_current: Vec<Course>,
    pub gpa_semesters: Vec<SavedSemester>,
    pub gpa_semester_name: String,
    pub password_guesses: f64,
}

impl Default for AppState {
    fn default() -> Self {
        let mut currency_rates = BTreeMap::new();
        currency_rates.insert("USD".to_string(), DEFAULT_USD_BDT);
        Self {
            dark: true,
            accent: DEFAULT_ACCENT,
            haptics: true,
            lakh_crore: true,
            favorites: vec!["currency".into(), "length".into(), "temperature".into()],
            history: Vec::new(),
            currency_rates,
            land: LandConfig::default(),
            gpa_current: Vec::new(),
            gpa_semesters: Vec::new(),
            gpa_semester_name: "Semester 1".to_string(),
            password_guesses: DEFAULT_GUESSES_PER_SECOND,
        }
    }
}

impl AppState {
    pub fn normalize(&mut self) {
        for c in &mut self.favorites {
            *c = c.trim().to_ascii_lowercase();
        }
        self.favorites.retain(|s| !s.is_empty());
        let mut seen = Vec::new();
        self.favorites.retain(|s| {
            if seen.iter().any(|x: &String| x == s) {
                false
            } else {
                seen.push(s.clone());
                true
            }
        });
        if self.history.len() > HISTORY_LIMIT {
            let excess = self.history.len() - HISTORY_LIMIT;
            self.history.drain(0..excess);
        }
        for rate in self.currency_rates.values_mut() {
            if !rate.is_finite() || *rate <= 0.0 {
                *rate = 1.0;
            }
        }
        if !self.password_guesses.is_finite() || self.password_guesses <= 0.0 {
            self.password_guesses = DEFAULT_GUESSES_PER_SECOND;
        }
        if self.gpa_semester_name.trim().is_empty() {
            self.gpa_semester_name = format!("Semester {}", self.gpa_semesters.len() + 1);
        }
        if self.land.katha_sqft <= 0.0 {
            self.land.katha_sqft = LandConfig::default().katha_sqft;
        }
        if self.land.bigha_katha <= 0.0 {
            self.land.bigha_katha = LandConfig::default().bigha_katha;
        }
        if self.land.decimal_sqft <= 0.0 {
            self.land.decimal_sqft = LandConfig::default().decimal_sqft;
        }
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|f| f == id)
    }

    /// Toggle a favorite and return its new state.
    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if let Some(pos) = self.favorites.iter().position(|f| f == id) {
            self.favorites.remove(pos);
            false
        } else {
            self.favorites.push(id.to_string());
            true
        }
    }

    pub fn add_history(&mut self, expression: &str, result: &str, value: f64, timestamp: u64) {
        self.history.push(HistoryEntry {
            expression: expression.to_string(),
            result: result.to_string(),
            value,
            timestamp,
        });
        if self.history.len() > HISTORY_LIMIT {
            let excess = self.history.len() - HISTORY_LIMIT;
            self.history.drain(0..excess);
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Save the current course list as a semester, returning the stored record.
    pub fn save_semester(&mut self) -> Result<SavedSemester, String> {
        let value =
            gpa(&self.gpa_current).ok_or_else(|| "Add at least one course first".to_string())?;
        let credits: f64 = self.gpa_current.iter().map(|c| c.credits).sum();
        let mut name = self.gpa_semester_name.trim().to_string();
        if name.is_empty() {
            name = format!("Semester {}", self.gpa_semesters.len() + 1);
        }
        let saved = SavedSemester {
            name,
            credits,
            gpa: value,
            courses: self.gpa_current.clone(),
        };
        self.gpa_semesters.push(saved.clone());
        self.gpa_current.clear();
        self.gpa_semester_name = format!("Semester {}", self.gpa_semesters.len() + 1);
        Ok(saved)
    }

    pub fn cgpa(&self) -> Option<f64> {
        cgpa(&self.gpa_semesters)
    }

    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<AppState>(&text) {
                Ok(mut state) => {
                    state.normalize();
                    state
                }
                Err(_) => Self::default(),
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = tmp_path(path);
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })
    }

    pub fn load_default() -> Self {
        Self::load(&state_path())
    }

    pub fn save_default(&self) {
        let _ = self.save(&state_path());
    }
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| STATE_FILE_NAME.to_string());
    name.push_str(&format!(".{}.tmp", std::process::id()));
    path.with_file_name(name)
}

/// Platform-specific storage directory (provided by `platform`).
pub fn state_path() -> PathBuf {
    crate::platform::data_dir().join(STATE_FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "rustly-test-{}-{}-{}.json",
            tag,
            std::process::id(),
            unique()
        ));
        p
    }

    fn unique() -> u128 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }

    #[test]
    fn defaults_match_product_requirements() {
        let s = AppState::default();
        assert!(s.dark);
        assert!(s.haptics);
        assert!(s.lakh_crore);
        assert_eq!(s.accent, DEFAULT_ACCENT);
        assert!(s.is_favorite("currency"));
        assert_eq!(s.password_guesses, DEFAULT_GUESSES_PER_SECOND);
        assert_close(s.currency_rates["USD"], DEFAULT_USD_BDT);
    }

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn roundtrip_persistence_and_atomic_write() {
        let p = temp_path("roundtrip");
        let mut s = AppState::default();
        s.dark = false;
        s.accent = [200, 30, 40];
        s.haptics = false;
        s.lakh_crore = false;
        s.add_history("2 + 2", "= 4", 4.0, 123);
        s.currency_rates.insert("USD".into(), 130.0);
        s.land.katha_sqft = 800.0;
        s.save(&p).unwrap();
        let loaded = AppState::load(&p);
        assert_eq!(s, loaded);
        assert!(!p
            .with_extension(format!("json.{}.tmp", std::process::id()))
            .exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn corrupt_and_partial_files_are_safe() {
        let p = temp_path("corrupt");
        fs::write(&p, "{ this is not json").unwrap();
        assert_eq!(AppState::load(&p), AppState::default());
        let _ = fs::remove_file(&p);

        let p2 = temp_path("partial");
        fs::write(&p2, r#"{"dark": false}"#).unwrap();
        let loaded = AppState::load(&p2);
        assert!(!loaded.dark);
        assert!(loaded.haptics);
        assert!(loaded.is_favorite("length"));
        let _ = fs::remove_file(&p2);

        let missing = temp_path("missing");
        assert_eq!(AppState::load(&missing), AppState::default());
    }

    #[test]
    fn favorites_toggle_and_dedupe() {
        let mut s = AppState::default();
        assert!(s.is_favorite("currency"));
        assert!(s.toggle_favorite("cash"));
        assert!(s.is_favorite("cash"));
        assert!(!s.toggle_favorite("cash"));
        assert!(!s.is_favorite("cash"));
        assert!(!s.toggle_favorite("currency"));
        assert!(!s.is_favorite("currency"));
        let mut dirty = AppState {
            favorites: vec!["Cash".into(), "cash".into(), "".into(), "cash".into()],
            ..Default::default()
        };
        dirty.normalize();
        assert_eq!(dirty.favorites, vec!["cash".to_string()]);
    }

    #[test]
    fn history_is_capped() {
        let mut s = AppState::default();
        for i in 0..(HISTORY_LIMIT + 25) {
            s.add_history(
                &format!("{i}+1"),
                &format!("= {}", i + 1),
                (i + 1) as f64,
                i as u64,
            );
        }
        assert_eq!(s.history.len(), HISTORY_LIMIT);
        assert_eq!(s.history[0].expression, "25+1");
        s.clear_history();
        assert!(s.history.is_empty());
    }

    #[test]
    fn gpa_semester_save_and_cgpa() {
        let mut s = AppState::default();
        assert!(s.save_semester().is_err());
        s.gpa_current = vec![
            Course::new("Math", 3.0, "A+"),
            Course::new("Physics", 3.0, "A"),
        ];
        let saved = s.save_semester().unwrap();
        assert_eq!(saved.credits, 6.0);
        assert_close(saved.gpa, 3.875);
        assert!(s.gpa_current.is_empty());
        assert_eq!(s.gpa_semester_name, "Semester 2");
        s.gpa_current = vec![Course::new("Lab", 2.0, "B")];
        let saved2 = s.save_semester().unwrap();
        assert_close(saved2.gpa, 3.0);
        let cg = s.cgpa().unwrap();
        assert_close(cg, (6.0 * 3.875 + 2.0 * 3.0) / 8.0);
    }
}
