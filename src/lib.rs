//! SafeLogin Kampus - library utama.
//!
//! Modul publik disediakan agar logika autentikasi, database, dan kriptografi
//! dapat diuji secara otomatis melalui folder `tests/`.

pub mod app;
pub mod auth;
pub mod benchmark;
pub mod cli;
pub mod crypto;
pub mod database;
pub mod models;
pub mod ui;
