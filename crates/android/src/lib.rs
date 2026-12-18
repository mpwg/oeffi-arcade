// SPDX-License-Identifier: AGPL-3.0-or-later
#![cfg(target_os = "android")]
#![deny(unsafe_code)]

// SAFETY: Einziger Export dieses Namens. android-activity ruft den Einstieg
// mit der Rust-ABI und dem von winit verwendeten AndroidApp-Typ auf.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: oeffi_arcade::AndroidApp) {
    if let Err(error) = oeffi_arcade::run_android(app) {
        eprintln!("Öffi Arcade konnte nicht starten: {error:#}");
    }
}
