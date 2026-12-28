// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! The files of Kokoro, the "Natural voices": what to download and check ([`component`]) and
//! the voices it has ([`voices`]). Apart from the engine that speaks with them
//! (`crate::engine::kokoro`), so what only installs them needs no ONNX Runtime bindings.

#[cfg_attr(not(feature = "engines"), allow(dead_code))]
pub mod component;
#[cfg_attr(not(feature = "engines"), allow(dead_code))]
pub(crate) mod voices;
