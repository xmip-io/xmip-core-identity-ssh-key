#![forbid(unsafe_code)]
// A Party's bytes and text are read here: every offset, length and index is
// checked and refused when it does not fit, never wrapped or a panic. The
// tests index what they wrote themselves.
#![cfg_attr(
    not(test),
    warn(clippy::arithmetic_side_effects, clippy::indexing_slicing)
)]

//! Identity by SSH key: who is claimed, `identify`, and whether that claim is true,
//! `authenticate`, each a feature of this one technology (ADR-0050, amendment
//! 2026-12-30).

#[cfg(feature = "authenticate")]
pub mod authenticate;
#[cfg(feature = "identify")]
pub mod identify;
