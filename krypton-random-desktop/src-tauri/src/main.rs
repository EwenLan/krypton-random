// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Install the rustls crypto provider before any TLS operations.
    // Required because both axum-server and reqwest use rustls 0.23,
    // which needs an explicit default provider at process startup.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    krypton_random_desktop_lib::run()
}
