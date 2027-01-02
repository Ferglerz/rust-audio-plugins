#![allow(clippy::type_complexity)]
mod application;
mod parent_window;
pub(crate) mod proxy;
mod window;

pub use parent_window::ParentWindow;

pub use application::Application;

pub use baseview::WindowScalePolicy;

/// A per-editor request, applied at a frame boundary outside pointer dispatch.
/// Only the UI thread touches the native window.
#[derive(Clone, Default)]
pub struct Fullscreen(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl vizia_core::prelude::Model for Fullscreen {}

impl Fullscreen {
    pub fn active(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn set(&self, active: bool) {
        self.0.store(active, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Native bounds before Vizia rounds to integer artwork coordinates.
#[derive(Clone, Copy)]
pub struct HostBounds(pub f64, pub f64);

/// Precise scroll motion in physical window pixels, delivered immediately before
/// the legacy line event so custom views can retain native trackpad momentum.
#[derive(Clone, Copy, Debug)]
pub struct PixelScroll {
    pub x: f32,
    pub y: f32,
}
use femtovg::renderer::OpenGl as Renderer;

mod keyboard;
pub use keyboard::KeyboardEventCaptured;
