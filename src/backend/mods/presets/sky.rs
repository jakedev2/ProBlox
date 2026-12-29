use super::ContentFiles;
use anyhow::{Context, Result, ensure};
use gtk::gdk_pixbuf::{InterpType, Pixbuf};
use std::fs;
use std::path::{Path, PathBuf};

const FACES: [&str; 6] = ["bk", "dn", "ft", "lf", "rt", "up"];
const SIZE: usize = 512;

pub fn color(style: &str, x: f32, y: f32, z: f32) -> [u8; 3] {
    let length = (x * x + y * y + z * z).sqrt();
    let (x, y, z) = (x / length, y / length, z / length);
    let wave = (x * 6. + z * 3.).sin() * 0.11 + (x * 13. - z * 4.).cos() * 0.04;
    let t = ((y.max(0.) * 1.6 + 0.01).sqrt() - 0.1).min(1.);
    let mix = |horizon: [f32; 3], zenith: [f32; 3], glow: [f32; 3], light: f32| {
        std::array::from_fn(|i| (horizon[i] * (1. - t) + zenith[i] * t + glow[i] * light) as u8)
    };
    match style {
        "aurora" => {
            let ribbon =
                ((y - 0.28 - wave).abs() * -9.).exp() * (0.75 + 0.24 * (x * 39. + z * 9.).sin());
            let mut axis = [x.abs(), y.abs(), z.abs()];
            axis.sort_unstable_by(f32::total_cmp);
            let stars = if y > 0.1
                && axis[2] - axis[1] > 0.018
                && ((x * 490.).floor() * 83.3
                    + (y * 490.).floor() * 62.1
                    + (z * 490.).floor() * 33.7)
                    .sin()
                    > 0.99994
            {
                0.9
            } else {
                0.
            };
            mix(
                [43., 49., 104.],
                [6., 8., 32.],
                [76., 213., 176.],
                ribbon + stars,
            )
        }
        "sunset" => {
            let light = ((y - 0.13 + wave * 0.3).abs() * -10.).exp();
            mix([255., 135., 106.], [55., 35., 113.], [40., 74., 27.], light)
        }
        _ => mix([199., 229., 255.], [42., 131., 220.], [0.; 3], 0.),
    }
}

fn direction(side: &str, u: f32, v: f32) -> (f32, f32, f32) {
    match side {
        "ft" => (u, v, 1.),
        "bk" => (-u, v, -1.),
        "rt" => (-1., v, u),
        "lf" => (1., v, -u),
        "up" => (v, 1., u),
        "dn" => (-v, -1., u),
        _ => unreachable!(),
    }
}

fn face(style: &str, side: &str) -> Vec<[u8; 3]> {
    (0..SIZE * SIZE)
        .map(|i| {
            let coordinate = |pixel: usize| (2 * pixel) as f32 / (SIZE - 1) as f32 - 1.;
            let (x, y, z) = direction(side, coordinate(i % SIZE), -coordinate(i / SIZE));
            color(style, x, y, z)
        })
        .collect()
}

fn rgb565([r, g, b]: [u8; 3]) -> u16 {
    (u16::from(r >> 3) << 11) | (u16::from(g >> 2) << 5) | u16::from(b >> 3)
}

fn block(pixels: [[u8; 3]; 16], out: &mut Vec<u8>) {
    let intensity = pixels.map(|[r, g, b]| i32::from(r) + i32::from(g) * 2 + i32::from(b));
    let mut lo = 0;
    let mut hi = 0;
    for i in 1..16 {
        if intensity[i] < intensity[lo] {
            lo = i;
        }
        if intensity[i] > intensity[hi] {
            hi = i;
        }
    }
    if rgb565(pixels[hi]) < rgb565(pixels[lo]) {
        std::mem::swap(&mut lo, &mut hi);
    }
    let a = rgb565(pixels[hi]);
    let b = rgb565(pixels[lo]);
    out.extend(a.to_le_bytes());
    out.extend(b.to_le_bytes());
    let mut indices = 0u32;
    let range = intensity[hi] - intensity[lo];
    if a != b && range != 0 {
        for (i, value) in intensity.iter().enumerate() {
            let step = ((value - intensity[lo]) * 3 + range / 2) / range;
            indices |= [1u32, 3, 2, 0][step as usize] << (i * 2);
        }
    }
    out.extend(indices.to_le_bytes());
}

fn dds(mut pixels: Vec<[u8; 3]>) -> Vec<u8> {
    let mut header = [0u32; 32];
    header[..8].copy_from_slice(&[
        u32::from_le_bytes(*b"DDS "),
        124,
        0xa1007,
        SIZE as u32,
        SIZE as u32,
        (SIZE * SIZE / 2) as u32,
        0,
        SIZE.ilog2() + 1,
    ]);
    header[19..22].copy_from_slice(&[32, 4, u32::from_le_bytes(*b"DXT1")]);
    header[27] = 0x401008;
    let mut out: Vec<u8> = header.into_iter().flat_map(u32::to_le_bytes).collect();
    let mut width = SIZE;
    loop {
        for y in (0..width).step_by(4) {
            for x in (0..width).step_by(4) {
                block(
                    std::array::from_fn(|i| {
                        pixels[(y + i / 4).min(width - 1) * width + (x + i % 4).min(width - 1)]
                    }),
                    &mut out,
                );
            }
        }
        if width == 1 {
            break;
        }
        for y in 0..width / 2 {
            for x in 0..width / 2 {
                let i = 2 * (y * width + x);
                pixels[y * width / 2 + x] = std::array::from_fn(|c| {
                    ([i, i + 1, i + width, i + width + 1]
                        .map(|j| u16::from(pixels[j][c]))
                        .iter()
                        .sum::<u16>()
                        / 4) as u8
                });
            }
        }
        width /= 2;
    }
    out
}

fn imported(folder: &Path, side: &str) -> Result<Vec<u8>> {
    let path = ["tex", "dds", "png", "jpg", "jpeg"]
        .into_iter()
        .flat_map(|ext| [format!("sky512_{side}.{ext}"), format!("{side}.{ext}")])
        .map(|name| folder.join(name))
        .find(|p| p.is_file())
        .with_context(|| {
            format!("Missing sky face {side}. Choose a folder with bk, dn, ft, lf, rt and up.")
        })?;
    ensure!(
        fs::metadata(&path)?.len() <= 16 * 1024 * 1024,
        "Sky face exceeds 16 MiB"
    );
    let data = fs::read(&path)?;
    if data.starts_with(b"DDS ") {
        ensure!(
            data.len() >= 136 && &data[84..88] == b"DXT1",
            "Expected a DXT1 sky texture"
        );
        let size = u32::from_le_bytes(data[12..16].try_into()?) as usize;
        ensure!(
            matches!(size, 256 | 512 | 1024 | 2048)
                && data[12..16] == data[16..20]
                && data.len() >= 128 + size * size / 2,
            "Invalid or truncated sky texture"
        );
        return Ok(data);
    }
    let image = Pixbuf::from_file_at_scale(path, SIZE as i32, SIZE as i32, true)?;
    ensure!(image.width() == image.height(), "Sky faces must be square");
    let image = image
        .scale_simple(SIZE as i32, SIZE as i32, InterpType::Bilinear)
        .context("Cannot resize sky")?;
    let bytes = image.read_pixel_bytes();
    let stride = image.rowstride() as usize;
    let channels = image.n_channels() as usize;
    Ok(dds((0..SIZE * SIZE)
        .map(|i| {
            let offset = i / SIZE * stride + i % SIZE * channels;
            [bytes[offset], bytes[offset + 1], bytes[offset + 2]]
        })
        .collect()))
}

pub fn load(style: &str) -> Result<Vec<Vec<u8>>> {
    let faces = FACES
        .iter()
        .map(|side| match style {
            "aurora" | "sunset" => Ok(dds(face(style, side))),
            _ => imported(Path::new(style), side),
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        faces.iter().all(|data| data[12..20] == faces[0][12..20]),
        "Sky faces must be the same size"
    );
    Ok(faces)
}

pub fn apply(root: PathBuf, backup: PathBuf, style: &str) -> Result<()> {
    if style.is_empty() && !backup.exists() {
        return Ok(());
    }
    ensure!(root.is_dir(), "Roblox sky directory is unavailable");
    let mut files = ContentFiles::open_clean(root.clone(), backup.clone())?;
    if style.is_empty() {
        return Ok(());
    }
    let paths = FACES.map(|face| PathBuf::from(format!("sky512_{face}.tex")));
    ensure!(
        paths.iter().all(|path| files.exists(path)),
        "Missing Roblox sky textures"
    );
    let faces = load(style)?;
    for (path, bytes) in paths.iter().zip(faces) {
        if let Err(error) = files.place_bytes(path, &bytes) {
            ContentFiles::open_clean(root, backup)?;
            return Err(error.into());
        }
    }
    files.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge_pixel(data: &[u8], edge: char, i: usize) -> [i32; 3] {
        let (x, y) = match edge {
            'L' => (0, i),
            'R' => (SIZE - 1, i),
            'T' => (i, 0),
            'B' => (i, SIZE - 1),
            _ => unreachable!(),
        };
        let start = 128 + 8 * (y / 4 * (SIZE / 4) + x / 4);
        let block = &data[start..start + 8];
        let decode = |at: usize| {
            let c = i32::from(u16::from_le_bytes([block[at], block[at + 1]]));
            [
                (c >> 11) * 255 / 31,
                ((c >> 5) & 63) * 255 / 63,
                (c & 31) * 255 / 31,
            ]
        };
        let a = decode(0);
        let b = decode(2);
        match (block[4 + y % 4] >> (2 * (x % 4))) & 3 {
            0 => a,
            1 => b,
            2 => std::array::from_fn(|c| (2 * a[c] + b[c]) / 3),
            _ => std::array::from_fn(|c| (a[c] + 2 * b[c]) / 3),
        }
    }

    #[test]
    fn compressed_skies_match_at_all_twelve_roblox_edges() {
        let edges = [
            ("ft", 'L', "rt", 'R', false),
            ("ft", 'R', "lf", 'L', false),
            ("bk", 'L', "lf", 'R', false),
            ("bk", 'R', "rt", 'L', false),
            ("ft", 'T', "up", 'R', true),
            ("ft", 'B', "dn", 'R', false),
            ("bk", 'T', "up", 'L', false),
            ("bk", 'B', "dn", 'L', true),
            ("lf", 'T', "up", 'T', true),
            ("lf", 'B', "dn", 'B', true),
            ("rt", 'T', "up", 'B', false),
            ("rt", 'B', "dn", 'T', false),
        ];
        for style in ["aurora", "sunset"] {
            let faces = FACES
                .into_iter()
                .zip(load(style).unwrap())
                .collect::<std::collections::HashMap<_, _>>();
            for (first, left, second, right, reverse) in edges {
                let mut worst = 0;
                let mut total = 0;
                for i in 0..SIZE {
                    let j = if reverse { SIZE - 1 - i } else { i };
                    let a = edge_pixel(&faces[first], left, i);
                    let b = edge_pixel(&faces[second], right, j);
                    let error = (0..3).map(|c| (a[c] - b[c]).abs()).max().unwrap();
                    total += error;
                    worst = worst.max(error);
                }
                let mean = total as f32 / SIZE as f32;
                assert!(
                    mean < 3. && worst <= 20,
                    "{style} {first}{left}/{second}{right} mean {mean} worst {worst}"
                );
            }
        }
    }

    #[test]
    fn import_requires_six_square_images() {
        let root = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        fs::create_dir_all(&root).unwrap();
        let image = super::super::wheel("ice", 64)
            .save_to_bufferv("png", &[])
            .unwrap();
        let path = root.to_str().unwrap();
        for name in FACES {
            fs::write(root.join(format!("{name}.png")), &image).unwrap();
        }
        assert_eq!(load(path).unwrap().len(), 6);
        fs::remove_file(root.join("bk.png")).unwrap();
        assert!(load(path).is_err());
        fs::write(
            root.join("bk.png"),
            super::super::sky_preview("sunset")
                .save_to_bufferv("png", &[])
                .unwrap(),
        )
        .unwrap();
        assert!(load(path).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn replaces_six_faces_and_restores_originals() {
        let test = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        let root = test.join("sky");
        let backup = test.join("backups");
        fs::create_dir_all(&root).unwrap();
        let paths = FACES.map(|name| root.join(format!("sky512_{name}.tex")));
        for path in &paths {
            fs::write(path, "original").unwrap();
        }
        let change = |name| apply(root.clone(), backup.clone(), name);
        change("aurora").unwrap();
        for path in &paths {
            let data = fs::read(path).unwrap();
            assert_eq!(&data[..4], b"DDS ");
            assert_eq!(&data[84..88], b"DXT1");
            assert_eq!(data.len(), 174904);
        }
        assert!(load(root.to_str().unwrap()).is_ok());
        change("").unwrap();
        assert!(load(root.to_str().unwrap()).is_err());
        for path in &paths {
            assert_eq!(fs::read(path).unwrap(), b"original");
        }
        fs::remove_dir_all(test).unwrap();
    }
}
