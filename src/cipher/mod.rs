// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Authenticated encryption (duplex AEAD) built on the Sinha permutation.
//! Mirrors the `sinha.cipher` Python package.

pub mod aead;
pub mod api;

pub use aead::{padme, CipherError, MIN_BITS};
pub use api::{decrypt, decrypt_str, encrypt, SinhaCipher};
