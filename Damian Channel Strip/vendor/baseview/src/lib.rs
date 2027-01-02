#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod win;
#[cfg(target_os = "linux")]
mod x11;

mod clipboard;
mod event;
mod keyboard;
mod mouse_cursor;
mod window;
mod window_info;
mod window_open_options;

#[cfg(feature = "opengl")]
pub mod gl;

pub use clipboard::*;
pub use event::*;
pub use mouse_cursor::MouseCursor;
pub use window::*;
pub use window_info::*;
pub use window_open_options::*;

/// Available main-screen work area in logical pixels, when queried on the UI thread.
/// Platforms without a screen query return `None`.
pub fn available_screen_size() -> Option<Size> {
    #[cfg(target_os = "macos")]
    {
        macos::available_screen_size()
    }
    #[cfg(target_os = "windows")]
    unsafe {
        use winapi::um::winuser::{SystemParametersInfoW, SPI_GETWORKAREA};
        let mut rect: winapi::shared::windef::RECT = std::mem::zeroed();
        let ok = SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect as *mut _ as *mut _, 0);
        (ok != 0).then(|| Size::new((rect.right - rect.left) as f64, (rect.bottom - rect.top) as f64))
    }
    #[cfg(target_os = "linux")]
    {
        // Avoid a new X connection for every pixel of a resize gesture.
        static SCREEN: std::sync::OnceLock<Option<Size>> = std::sync::OnceLock::new();
        *SCREEN.get_or_init(|| {
            let (connection, number) = xcb::Connection::connect(None).ok()?;
            let screen = connection.get_setup().roots().nth(number as usize)?;
            Some(Size::new(screen.width_in_pixels() as f64, screen.height_in_pixels() as f64))
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        None
    }
}
