// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! Text-to-speech for Droiduin. The client side of `droiduin-speech`, the prefix's shared
//! helper: its protocol ([`protocol`]) and how to reach it ([`connect`]); its engines
//! ([`engine`], with the `engines` feature); and Kokoro's component, for whoever installs it
//! ([`kokoro`], with the `voice-files` feature). The helper's queues and server are the `droiduin-speech` binary of this crate.

pub mod connect;
#[cfg(feature = "engines")]
pub mod engine;
#[cfg(feature = "voice-files")]
pub mod kokoro;
pub mod protocol;

/// Whether diagnostic lines are on (`DROIDUIN_VERBOSE=1`, which the helper inherits from the
/// process that started it).
pub fn verbose() -> bool {
    static VERBOSE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VERBOSE.get_or_init(|| std::env::var_os("DROIDUIN_VERBOSE").is_some_and(|v| v == "1"))
}
