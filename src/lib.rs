// SPDX-License-Identifier: AGPL-3.0-or-later
pub mod assets;
pub mod drive;
pub mod game;
pub mod life;
pub mod mesh;
pub mod model;
pub mod route;
#[cfg(not(target_os = "android"))]
pub mod sound;
pub mod street;
pub mod vehicle;

// Auf Android startet dieselbe Anwendung als Bibliothek über NativeActivity.
#[cfg(all(target_os = "android", not(test)))]
extern crate self as oeffi_arcade;
#[cfg(all(target_os = "android", not(test)))]
#[path = "app.rs"]
mod app;
#[cfg(all(target_os = "android", not(test)))]
pub use app::run_android;
#[cfg(all(target_os = "android", not(test)))]
pub use winit::platform::android::activity::AndroidApp;
