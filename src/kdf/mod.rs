// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Memory-hard KDF (ROMix) and password-strength helpers.
//! Mirrors the `sinha.kdf` Python package.

pub mod passwords;
pub mod romix;

pub use passwords::{crack_time, estimate_entropy, generate_passphrase, WeakPasswordError};
pub use romix::{calibrate, derive_key, MAX_LOGN, MAX_PASSES, MIN_LOGN};
