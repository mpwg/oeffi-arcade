// SPDX-License-Identifier: AGPL-3.0-or-later
// Android startet die Bibliothek über NativeActivity. Die Desktop-Binärdatei
// behält die bisherigen Test- und Benchmarknamen im Wurzelmodul.
#[cfg(not(target_os = "android"))]
include!("app.rs");

#[cfg(target_os = "android")]
fn main() -> anyhow::Result<()> {
    anyhow::bail!("Öffi Arcade für Android mit tools/paket_android.py als APK bauen.")
}
