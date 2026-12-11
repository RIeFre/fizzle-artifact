//! Fizzle's own environment variables, kept beyond the program's environment.
//!
//! The `exec*` hooks pass LD_PRELOAD and Fizzle's shared-memory variables to
//! the new image. A program may replace its whole environment before exec
//! (sshd builds a fresh one for the session shell), which made those hooks
//! panic on `env::var(..).unwrap()`. Values are remembered when Fizzle sets
//! them or first reads them, and the saved copy is used when the program's
//! environment no longer holds them.

use std::{env, ffi::CString, sync::Mutex};

use crate::constants::*;

static SAVED: Mutex<Vec<(&'static str, String)>> = Mutex::new(Vec::new());

const EXEC_VARS: [&str; 6] = [
    "LD_PRELOAD",
    FIZZLE_MEMORY_ENV,
    FIZZLE_MEMORY_OFFSET_ENV,
    FIZZLE_ALLOC_ENV,
    FIZZLE_ALLOC_OFFSET_ENV,
    FIZZLE_CLEANUP_CHILDREN_ENV,
];

fn save(name: &'static str, value: &str) {
    let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    match saved.iter_mut().find(|(n, _)| *n == name) {
        Some((_, v)) => {
            if v != value {
                *v = value.to_string();
            }
        }
        None => saved.push((name, value.to_string())),
    }
}

/// Sets `name` in the environment and remembers it.
pub fn set(name: &'static str, value: impl AsRef<str>) {
    let value = value.as_ref();
    env::set_var(name, value);
    save(name, value);
}

/// Returns `name` from the environment, else its remembered value.
pub fn get(name: &'static str) -> Option<String> {
    match env::var(name) {
        Ok(value) => {
            save(name, &value);
            Some(value)
        }
        Err(_) => SAVED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone()),
    }
}

/// Remembers the variables the first process inherits.
pub fn remember_inherited() {
    for name in EXEC_VARS {
        let _ = get(name);
    }
}

/// `NAME=value` entries an exec'd image needs to rejoin Fizzle. A variable
/// that was never set (FIZZLE_CLEANUP_CHILDREN outside the cells that use it)
/// is left out.
pub fn exec_vars() -> Vec<CString> {
    EXEC_VARS
        .iter()
        .filter_map(|name| get(name).map(|v| CString::new(format!("{name}={v}")).unwrap()))
        .collect()
}
