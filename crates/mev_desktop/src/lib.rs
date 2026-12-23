//! Desktop application services usable from any shell.

#[cfg(feature = "dialogs")]
pub mod dialogs;
pub mod logs;
pub mod paths;
#[cfg(any(feature = "toml", feature = "json"))]
pub mod settings;

pub use logs::LogBuffer;
pub use paths::{AppId, AppPaths};
#[cfg(any(feature = "toml", feature = "json"))]
pub use settings::{Format, Settings};

/// Set the macOS Dock and app-switcher icon from PNG bytes.
///
/// Winit ignores per-window icons on macOS because Dock icons belong to
/// `NSApplication`. Returns `false` off macOS, off the main thread, or when
/// the image fails to decode.
#[cfg(feature = "native")]
#[must_use]
pub fn set_macos_app_icon(png_bytes: &[u8]) -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::{AnyThread, MainThreadMarker};
        use objc2_app_kit::{NSApplication, NSImage};
        use objc2_foundation::NSData;

        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let data = NSData::with_bytes(png_bytes);
        if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
            let app = NSApplication::sharedApplication(mtm);
            // SAFETY: `image` is a valid, non-nil `NSImage`.
            unsafe { app.setApplicationIconImage(Some(&image)) };
            return true;
        }
        false
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = png_bytes;
        false
    }
}
