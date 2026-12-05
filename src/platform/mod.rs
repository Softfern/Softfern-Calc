//! Small platform integrations. Unsupported features are reported rather than
//! silently ignored, so the rest of the application stays portable.

use std::path::Path;

use auto_launch::{AutoLaunchBuilder, WindowsEnableMode};

use crate::{APP_NAME, Result, SoftfernError};

/// Enables or disables launching at system startup (current user only).
pub fn set_startup(enabled: bool) -> Result<()> {
    let executable = std::env::current_exe()?;
    let no_args: &[&str] = &[];
    let auto = AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&executable.to_string_lossy())
        .set_args(no_args)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
        .map_err(|error| SoftfernError::Platform(error.to_string()))?;
    if enabled {
        auto.enable()
    } else {
        auto.disable()
    }
    .map_err(|error| SoftfernError::Platform(error.to_string()))
}

pub fn startup_supported() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

pub fn always_on_top_supported() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

pub fn open_url(url: &str) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(SoftfernError::InvalidInput(
            "Only http(s) links can be opened".to_owned(),
        ));
    }
    open_path(url)
}

#[cfg(windows)]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", target])
        .spawn()?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("xdg-open").arg(target).spawn()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("open").arg(target).spawn()?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn open_path(_target: &str) -> Result<()> {
    Err(SoftfernError::Platform(
        "Opening links is unsupported on this platform".to_owned(),
    ))
}

/// Generates the RGBA window icon in code: a fern-green badge with a small
/// calculator mark. No external image decoder or runtime file lookup.
pub fn app_icon(size: u32) -> Vec<u8> {
    let size = size.clamp(16, 128);
    let mut pixels = vec![0_u8; (size * size * 4) as usize];
    let accent = (63_u8, 125_u8, 90_u8);

    for y in 0..size {
        for x in 0..size {
            let nx = x as f32 / size as f32;
            let ny = y as f32 / size as f32;
            let in_badge = rounded_rect(nx, ny, 0.04, 0.04, 0.96, 0.96, 0.20);
            let in_body = rounded_rect(nx, ny, 0.26, 0.14, 0.74, 0.88, 0.06);
            let in_display = rounded_rect(nx, ny, 0.32, 0.22, 0.68, 0.38, 0.02);
            let button = (nx > 0.35 && nx < 0.47 || nx > 0.53 && nx < 0.65)
                && ((ny > 0.46 && ny < 0.55)
                    || (ny > 0.60 && ny < 0.69)
                    || (ny > 0.74 && ny < 0.83));
            let (r, g, b, a) = if in_badge {
                if in_body {
                    if in_display || button {
                        (accent.0, accent.1, accent.2, 255)
                    } else {
                        (247, 250, 245, 255)
                    }
                } else {
                    (accent.0, accent.1, accent.2, 255)
                }
            } else {
                (0, 0, 0, 0)
            };
            let index = ((y * size + x) * 4) as usize;
            pixels[index] = r;
            pixels[index + 1] = g;
            pixels[index + 2] = b;
            pixels[index + 3] = a;
        }
    }
    pixels
}

fn rounded_rect(
    nx: f32,
    ny: f32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
) -> bool {
    if nx < left || nx > right || ny < top || ny > bottom {
        return false;
    }
    let top_left = (left + radius, top + radius);
    if nx < top_left.0 && ny < top_left.1 {
        return (nx - top_left.0).powi(2) + (ny - top_left.1).powi(2) <= radius.powi(2);
    }
    let top_right = (right - radius, top + radius);
    if nx > top_right.0 && ny < top_right.1 {
        return (nx - top_right.0).powi(2) + (ny - top_right.1).powi(2) <= radius.powi(2);
    }
    let bottom_left = (left + radius, bottom - radius);
    if nx < bottom_left.0 && ny > bottom_left.1 {
        return (nx - bottom_left.0).powi(2) + (ny - bottom_left.1).powi(2) <= radius.powi(2);
    }
    let bottom_right = (right - radius, bottom - radius);
    if nx > bottom_right.0 && ny > bottom_right.1 {
        return (nx - bottom_right.0).powi(2) + (ny - bottom_right.1).powi(2) <= radius.powi(2);
    }
    true
}

/// Exposed for path validation in tests and for future file dialogs.
pub fn is_directory(path: &Path) -> bool {
    path.is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_dimensions_and_alpha() {
        let icon = app_icon(32);
        assert_eq!(icon.len(), 32 * 32 * 4);
        assert!(icon.iter().any(|byte| *byte != 0));
        assert!(icon.iter().skip(3).step_by(4).any(|alpha| *alpha < 255));
    }

    #[test]
    fn urls_are_validated() {
        assert!(open_url("javascript:alert(1)").is_err());
        assert!(open_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn path_helper() {
        let directory = tempfile::tempdir().unwrap();
        assert!(is_directory(directory.path()));
        assert!(!is_directory(&directory.path().join("missing")));
    }
}
