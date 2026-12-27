//! Platform glue. Everything here is a thin shim: the UI and math never
//! depend on it directly except for storage location, clipboard and haptics.

use std::path::PathBuf;
use std::sync::OnceLock;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Directory where `state.json` is stored. On Android this is the app's
/// internal data directory (set from `android_main` before the UI starts).
pub fn data_dir() -> PathBuf {
    if let Some(dir) = DATA_DIR.get() {
        return dir.clone();
    }
    let fallback = default_data_dir();
    DATA_DIR.get_or_init(|| fallback).clone()
}

fn default_data_dir() -> PathBuf {
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("rustly");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home).join(".local/share/rustly");
            }
        }
        std::env::temp_dir().join("rustly")
    }
    #[cfg(target_os = "android")]
    {
        // Should have been initialised from AndroidApp; keep a private fallback.
        PathBuf::from("/data/data/com.rustly.app/files")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
    /// Primary key press.
    Light,
    /// Destructive / confirm action.
    Medium,
}

/// Short tactile feedback. No-op on desktop platforms.
pub fn haptic(kind: Haptic) {
    #[cfg(target_os = "android")]
    {
        android::haptic(kind);
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = kind;
    }
}

/// Copy text to the system clipboard. On desktop the caller should also send
/// egui's own copy event; this function handles the Android side.
pub fn copy_text(_text: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        android::copy_text(_text)
    }
    #[cfg(not(target_os = "android"))]
    {
        true
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::{Haptic, DATA_DIR};
    use android_activity::AndroidApp;
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;
    use std::sync::OnceLock;

    static APP: OnceLock<AndroidApp> = OnceLock::new();

    /// Remember the activity / VM and the app's private data directory.
    pub fn init(app: AndroidApp) {
        if let Some(path) = app.internal_data_path() {
            let _ = DATA_DIR.set(path);
        }
        let _ = APP.set(app);
        // Attach this thread once so the first haptic/copy call has no warmup.
        let _ = with_env(|_env, _act| Ok(()));
    }

    fn with_env<T>(
        f: impl FnOnce(&mut jni::JNIEnv, &JObject) -> jni::errors::Result<T>,
    ) -> Option<T> {
        let app = APP.get()?;
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        // The activity pointer belongs to android-activity; borrow it without
        // letting JObject's Drop delete the underlying reference.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        let out = f(&mut env, &activity).ok();
        std::mem::forget(activity);
        out
    }

    pub fn haptic(kind: Haptic) {
        // android.view.HapticFeedbackConstants:
        // LONG_PRESS = 0, VIRTUAL_KEY = 1, KEYBOARD_TAP = 3, CONTEXT_CLICK = 6
        let constant: i32 = match kind {
            Haptic::Light => 3,
            Haptic::Medium => 0,
        };
        let _ = with_env(|env, act| {
            let window = env
                .call_method(act, "getWindow", "()Landroid/view/Window;", &[])?
                .l()?;
            let view = env
                .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?
                .l()?;
            env.call_method(
                &view,
                "performHapticFeedback",
                "(I)Z",
                &[JValue::Int(constant)],
            )?;
            Ok(())
        });
    }

    pub fn copy_text(text: &str) -> bool {
        with_env(|env, act| {
            let label = env.new_string("Rustly")?;
            let body = env.new_string(text)?;
            let clip = env
                .call_static_method(
                    "android/content/ClipData",
                    "newPlainText",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                    &[JValue::Object(&label), JValue::Object(&body)],
                )?
                .l()?;
            let service = env.new_string("clipboard")?;
            let manager = env
                .call_method(
                    act,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&service)],
                )?
                .l()?;
            env.call_method(
                &manager,
                "setPrimaryClip",
                "(Landroid/content/ClipData;)V",
                &[JValue::Object(&clip)],
            )?;
            Ok(())
        })
        .is_some()
    }
}

#[cfg(target_os = "android")]
pub use android::init as android_init;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_is_absolute_and_stable() {
        let a = data_dir();
        let b = data_dir();
        assert_eq!(a, b);
        assert!(a.is_absolute());
        assert!(a.ends_with("rustly"));
    }

    #[test]
    fn desktop_haptic_and_copy_are_safe_noops() {
        haptic(Haptic::Light);
        haptic(Haptic::Medium);
        assert!(copy_text("hello"));
    }
}
