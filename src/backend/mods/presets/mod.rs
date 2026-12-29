mod sky;
use super::{ContentFiles, ModSettings, paths, roblox};
use crate::backend::background::run_quietly;
use crate::state::Client;
use anyhow::{Context, Result, ensure};
use gtk::{
    gdk_pixbuf::{Colorspace, Pixbuf},
    glib,
};
use std::fs;
use std::path::{Path, PathBuf};

fn image(width: i32, height: i32, pixel: impl Fn(f32, f32) -> [u8; 4]) -> Pixbuf {
    let bytes: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            let x = ((i % width) as f32 + 0.5) * 2. / width as f32 - 1.;
            let y = ((i / width) as f32 + 0.5) * 2. / height as f32 - 1.;
            pixel(x, y)
        })
        .collect();
    Pixbuf::from_bytes(
        &glib::Bytes::from_owned(bytes),
        Colorspace::Rgb,
        true,
        8,
        width,
        height,
        width * 4,
    )
}

pub fn sky_preview(style: &str) -> Pixbuf {
    image(360, 144, |x, y| {
        let [r, g, b] = sky::color(style, x, 0.33 - y * 0.45, 1.);
        [r, g, b, 255]
    })
}

pub fn wheel(style: &str, size: i32) -> Pixbuf {
    image(size, size, |x, y| {
        let radius = x.hypot(y);
        let angle = y.atan2(x);
        let color = match style {
            "prism" => [0., 2.094, 4.189].map(|offset| (167. + 88. * (angle + offset).cos()) as u8),
            "ice" => [122, 209, 255],
            _ => [203, 206, 215],
        };
        let spoke = ((angle + std::f32::consts::FRAC_PI_8) * 4.).sin().abs();
        if radius > 0.995 {
            [0; 4]
        } else if (0.956..0.985).contains(&radius)
            || (0.32..0.35).contains(&radius)
            || (radius > 0.35 && spoke < 0.027)
        {
            [color[0], color[1], color[2], 240]
        } else if radius < 0.32 {
            [16, 16, 21, 220]
        } else {
            [color[0] / 3, color[1] / 3, color[2] / 3, 95]
        }
    })
}

fn png(path: &Path) -> Result<Vec<u8>> {
    ensure!(
        fs::metadata(path)?.len() <= 8 * 1024 * 1024,
        "Image exceeds 8 MiB"
    );
    let data = fs::read(path)?;
    ensure!(
        data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() > 24,
        "Choose a PNG image"
    );
    let width = u32::from_be_bytes(data[16..20].try_into()?);
    let height = u32::from_be_bytes(data[20..24].try_into()?);
    ensure!(
        (1..=2048).contains(&width) && (1..=2048).contains(&height),
        "Choose an image up to 2048 × 2048"
    );
    let picture = Pixbuf::from_file(path)?;
    Ok(picture.save_to_bufferv("png", &[])?)
}

pub fn validate(path: PathBuf, is_sky: bool, done: impl FnOnce(Result<String>) + 'static) {
    run_quietly(
        move || {
            let value = path.to_str().context("Invalid preset path")?;
            if is_sky {
                sky::load(value)?;
            } else {
                png(&path)?;
            }
            Ok(value.to_owned())
        },
        done,
    )
}

pub fn preview(path: String, done: impl FnOnce(String, gtk::gdk::Texture) + 'static) {
    run_quietly(
        move || {
            let folder = Path::new(&path);
            let file = if folder.is_dir() {
                [
                    "ft.png",
                    "sky512_ft.png",
                    "ft.jpg",
                    "sky512_ft.jpg",
                    "ft.jpeg",
                    "sky512_ft.jpeg",
                    "ArrowCursor.png",
                ]
                .iter()
                .map(|name| folder.join(name))
                .find(|p| p.is_file())
                .context("No preview")?
            } else {
                folder.to_owned()
            };
            let preview = Pixbuf::from_file_at_scale(file, 360, 160, true)?;
            Ok((path, gtk::gdk::Texture::for_pixbuf(&preview)))
        },
        move |result| {
            if let Ok((path, texture)) = result {
                done(path, texture);
            }
        },
    );
}

fn replace_wheel(files: &mut ContentFiles, style: &str) -> Result<()> {
    if style.is_empty() {
        return Ok(());
    }
    let data = match style {
        "ice" | "prism" => wheel(style, 768).save_to_bufferv("png", &[])?,
        _ => png(Path::new(style))?,
    };
    let mut replaced = false;
    for size in ["Small", "Large", "TenFoot"] {
        for suffix in ["", "@2x", "@3x"] {
            let path = PathBuf::from(format!(
                "textures/ui/Emotes/{size}/SegmentedCircle{suffix}.png"
            ));
            if files.exists(&path) {
                files.place_bytes(&path, &data)?;
                replaced = true;
            }
        }
    }
    ensure!(replaced, "No Roblox emote wheel textures found");
    Ok(())
}

pub fn apply(files: &mut ContentFiles, settings: &ModSettings, version: &str) -> Result<()> {
    let sky = sky::apply(
        roblox::app_path(Client::Player).join("PlatformContent/pc/textures/sky"),
        paths::xylarblox_data_directory()
            .join("sky-backup")
            .join(version),
        &settings.sky,
    );
    let wheel = replace_wheel(files, &settings.wheel);
    if !settings.floating_cursor.is_empty() {
        let bytes = png(Path::new(&settings.floating_cursor))?;
        files.place_bytes(
            Path::new("textures/Cursors/KeyboardMouse/ArrowFarCursor.png"),
            &bytes,
        )?;
    }
    sky.and(wheel)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_presets_replace_only_available_sizes_and_restore() {
        let test = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        let root = test.join("content");
        let path = root.join("textures/ui/Emotes/Large/SegmentedCircle@2x.png");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"original").unwrap();
        let open = || ContentFiles::open_clean(root.clone(), test.join("backup")).unwrap();
        let mut files = open();
        replace_wheel(&mut files, "prism").unwrap();
        files.finish().unwrap();
        assert!(png(&path).is_ok());
        open().finish().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"original");
        fs::remove_dir_all(test).unwrap();
    }
}
