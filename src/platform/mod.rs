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
    let size = size.clamp(16, 256);
    draw_fern_badge_icon(size)
}

/// Draws the fern-green badge icon with a small calculator mark.
///
/// Windows needs icon sizes up to 256×256 so Explorer and the taskbar can
/// show the application icon instead of falling back to a generic executable
/// mark. All sizes share the same drawing logic.
fn draw_fern_badge_icon(size: u32) -> Vec<u8> {
    let mut pixels = vec![0_u8; (size * size * 4) as usize];
    let accent = (47_u8, 112_u8, 68_u8);
    let body = (247_u8, 250_u8, 245_u8);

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
                        (body.0, body.1, body.2, 255)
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

/// Returns an ICO resource containing the standard Windows taskbar sizes
/// (16, 24, 32, 48, 64, 128 and 256 pixels) as RGBA bitmap blocks with a
/// simple DIY ICO header. This is used by the Windows installer so the
/// installed executable and shortcuts carry the Softfern taskbar icon.
#[cfg(windows)]
pub fn app_icon_ico() -> Vec<u8> {
    use std::io::Write;

    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let mut image_data = Vec::new();
    let mut dir_entries = Vec::new();

    let mut offset = 6u32 + sizes.len() as u32 * 16;
    for size in sizes {
        let rgba = draw_fern_badge_icon(size);
        let width = if size >= 256 { 0 } else { size as u8 };
        let height = if size >= 256 { 0 } else { size as u8 };
        let entry = [
            width,
            height,
            0, // color count
            0, // reserved
            0,
            1,  // color planes
            32, // bits per pixel
            (rgba.len() as u32).to_le_bytes()[0],
            (rgba.len() as u32).to_le_bytes()[1],
            (rgba.len() as u32).to_le_bytes()[2],
            (rgba.len() as u32).to_le_bytes()[3],
            offset.to_le_bytes()[0],
            offset.to_le_bytes()[1],
            offset.to_le_bytes()[2],
            offset.to_le_bytes()[3],
        ];
        dir_entries.extend_from_slice(&entry);
        image_data.extend_from_slice(&rgba);
        offset += rgba.len() as u32;
    }

    let mut out = Vec::new();
    out.write_all(&[
        0, 0, // reserved
        1, 0, // type: icon
    ])
    .ok();
    out.write_all(&(sizes.len() as u16).to_le_bytes()).ok();
    out.extend_from_slice(&dir_entries);
    out.extend_from_slice(&image_data);
    out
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
