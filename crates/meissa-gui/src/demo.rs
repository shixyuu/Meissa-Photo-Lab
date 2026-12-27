//! Generates realistic synthetic 14-bit CFA DNG sample RAWs so users can explore the GUI
//! immediately without supplying external camera files.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use meissa_core::BayerPattern;

struct DemoDngSpec<'a> {
    make: &'a str,
    model: &'a str,
    lens: &'a str,
    iso: u16,
    exposure_time: (u32, u32),
    f_number: (u32, u32),
    focal_length: (u32, u32),
    dual_iso: Option<(u8, f32)>,
    read_noise_adu: f32,
}

/// Writes 3 demo CFA DNGs into a temporary directory and returns their paths.
pub fn generate_demo_raws() -> std::io::Result<Vec<PathBuf>> {
    let dir = std::env::temp_dir().join("meissa_demo_raws");
    std::fs::create_dir_all(&dir)?;

    let p1 = dir.join("01_studio_colorchart.dng");
    let p2 = dir.join("02_ml_dual_iso_3ev.dng");
    let p3 = dir.join("03_high_iso_night.dng");

    let (w, h) = (320, 214);

    // 1. Clean studio color patches + tonal ramp
    write_cfa_dng(
        &p1,
        w,
        h,
        &DemoDngSpec {
            make: "Canon",
            model: "EOS 5D Mark III",
            lens: "EF 50mm f/1.4 USM",
            iso: 100,
            exposure_time: (1, 125),
            f_number: (40, 10),
            focal_length: (50, 1),
            dual_iso: None,
            read_noise_adu: 8.0,
        },
        |y, x, ch| {
            let fx = x as f32 / w as f32;
            let fy = y as f32 / h as f32;
            if fy > 0.78 {
                // Bottom grayscale ramp
                return (0.02 + 0.85 * fx).powf(1.2);
            }
            // 6x4 colorchecker-inspired grid
            let cols = 6;
            let rows = 4;
            let gx = ((fx * cols as f32).floor() as usize).min(cols - 1);
            let gy = ((fy / 0.78 * rows as f32).floor() as usize).min(rows - 1);
            let lx = (fx * cols as f32).fract();
            let ly = (fy / 0.78 * rows as f32).fract();
            if lx < 0.06 || lx > 0.94 || ly < 0.06 || ly > 0.94 {
                return 0.025;
            }
            const PATCHES: [[f32; 3]; 24] = [
                [0.14, 0.08, 0.06], [0.46, 0.25, 0.18], [0.10, 0.17, 0.30], [0.09, 0.16, 0.07],
                [0.24, 0.20, 0.42], [0.14, 0.45, 0.38], [0.62, 0.19, 0.04], [0.08, 0.11, 0.39],
                [0.48, 0.09, 0.12], [0.14, 0.05, 0.17], [0.35, 0.49, 0.06], [0.68, 0.38, 0.04],
                [0.05, 0.08, 0.32], [0.07, 0.29, 0.08], [0.42, 0.05, 0.05], [0.74, 0.56, 0.04],
                [0.46, 0.09, 0.31], [0.04, 0.24, 0.37], [0.85, 0.85, 0.85], [0.52, 0.52, 0.52],
                [0.28, 0.28, 0.28], [0.13, 0.13, 0.13], [0.055, 0.055, 0.055], [0.015, 0.015, 0.015],
            ];
            PATCHES[gy * cols + gx][ch]
        },
    )?;

    // 2. Magic Lantern Dual ISO 3-EV HDR landscape (sunlit sky + deep shadow foreground)
    write_cfa_dng(
        &p2,
        w,
        h,
        &DemoDngSpec {
            make: "Canon",
            model: "EOS 5D Mark III (ML DualISO)",
            lens: "EF 24-70mm f/2.8L II USM",
            iso: 100,
            exposure_time: (1, 250),
            f_number: (80, 10),
            focal_length: (35, 1),
            dual_iso: Some((2, 3.0)),
            read_noise_adu: 22.0,
        },
        |y, x, ch| {
            let fx = x as f32 / w as f32;
            let fy = y as f32 / h as f32;
            let ridge = 0.50 + 0.09 * (fx * 5.2).sin() + 0.04 * (fx * 13.7 + 0.8).cos();
            let sun_dx = fx - 0.72;
            let sun_dy = fy - 0.26;
            let sun_d2 = sun_dx * sun_dx + sun_dy * sun_dy;
            if fy < ridge {
                // Bright sunset sky with HDR sun disc
                let t = (fy / ridge).clamp(0.0, 1.0);
                let sky = [0.18 + 0.34 * t, 0.14 + 0.20 * t, 0.28 + 0.06 * (1.0 - t)][ch];
                let glow = 0.55 * (-sun_d2 / 0.018).exp();
                sky + glow * [1.0, 0.72, 0.35][ch]
            } else {
                // Deep shadow mountain slope with subtle textures (benefits from +3 EV Dual ISO recovery)
                let dist = (fy - ridge) / (1.0 - ridge);
                let tex = 0.004 * (fx * 42.0).sin() * (fy * 35.0).cos();
                let base = [0.012, 0.015, 0.020][ch] * (1.0 - 0.45 * dist) + tex;
                base.max(0.003)
            }
        },
    )?;

    // 3. High-ISO noisy twilight scene showcasing RAW-domain GAT+NLM denoising
    write_cfa_dng(
        &p3,
        w,
        h,
        &DemoDngSpec {
            make: "Canon",
            model: "EOS 6D",
            lens: "EF 35mm f/1.4L USM",
            iso: 6400,
            exposure_time: (1, 15),
            f_number: (18, 10),
            focal_length: (35, 1),
            dual_iso: None,
            read_noise_adu: 140.0,
        },
        |y, x, ch| {
            let fx = x as f32 / w as f32;
            let fy = y as f32 / h as f32;
            let lamp_dx = fx - 0.38;
            let lamp_dy = fy - 0.55;
            let lamp = 0.65 * (-(lamp_dx * lamp_dx + lamp_dy * lamp_dy) / 0.010).exp();
            let horizon = 0.68;
            let mut v = if fy < horizon {
                [0.03, 0.045, 0.09][ch] + 0.05 * (fy / horizon) * [0.7, 0.5, 0.9][ch]
            } else {
                [0.035, 0.032, 0.038][ch]
            };
            // Crisp architecture edge to verify edge-preserving denoising
            if fx > 0.62 && fx < 0.78 && fy > 0.32 && fy < 0.74 {
                v = [0.14, 0.16, 0.21][ch];
                if ((x / 12) % 2 == 0) && ((y / 14) % 2 == 0) && fy < 0.66 {
                    v = [0.68, 0.50, 0.22][ch];
                }
            }
            v + lamp * [1.0, 0.78, 0.42][ch]
        },
    )?;

    Ok(vec![p1, p2, p3])
}

fn pseudo_normal(seed: u64) -> f32 {
    let mut s = 0.0_f32;
    let mut x = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    for _ in 0..6 {
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        s += (x & 0xFFFF) as f32 / 65536.0;
    }
    (s - 3.0) * std::f32::consts::SQRT_2
}

fn write_cfa_dng<F>(
    path: &Path,
    w: usize,
    h: usize,
    spec: &DemoDngSpec<'_>,
    scene: F,
) -> std::io::Result<()>
where
    F: Fn(usize, usize, usize) -> f32,
{
    let pattern = BayerPattern::Rggb;
    let bl = 2048.0_f32;
    let wl = 15_000.0_f32;
    let range = wl - bl;

    let mut pixels = Vec::with_capacity(w * h * 2);
    for y in 0..h {
        let gain = match spec.dual_iso {
            Some((phase, ev)) if ((y + 4 - (phase as usize)) & 3) < 2 => 2.0_f32.powf(ev),
            _ => 1.0,
        };
        for x in 0..w {
            let ch = pattern.color_at(y, x).rgb_index();
            const AS_SHOT_NEUTRAL: [f32; 3] = [0.5, 1.0, 0.65];
            let rad = (scene(y, x, ch) * AS_SHOT_NEUTRAL[ch]).max(0.0);
            let noise = if spec.read_noise_adu > 0.0 {
                pseudo_normal((y as u64) * 1_000_003 + x as u64 + spec.iso as u64 * 17)
                    * spec.read_noise_adu
            } else {
                0.0
            };
            let adu = (bl + rad * range * gain + noise).round().clamp(0.0, wl) as u16;
            pixels.extend_from_slice(&adu.to_le_bytes());
        }
    }

    let mut entries: BTreeMap<u16, (u16, u32, Vec<u8>)> = BTreeMap::new();
    let put_ascii = |m: &mut BTreeMap<u16, (u16, u32, Vec<u8>)>, tag: u16, s: &str| {
        let mut b = s.as_bytes().to_vec();
        b.push(0);
        m.insert(tag, (2, b.len() as u32, b));
    };
    let put_short = |m: &mut BTreeMap<u16, (u16, u32, Vec<u8>)>, tag: u16, vals: &[u16]| {
        let mut b = Vec::with_capacity(vals.len() * 2);
        for &v in vals {
            b.extend_from_slice(&v.to_le_bytes());
        }
        m.insert(tag, (3, vals.len() as u32, b));
    };
    let put_long = |m: &mut BTreeMap<u16, (u16, u32, Vec<u8>)>, tag: u16, vals: &[u32]| {
        let mut b = Vec::with_capacity(vals.len() * 4);
        for &v in vals {
            b.extend_from_slice(&v.to_le_bytes());
        }
        m.insert(tag, (4, vals.len() as u32, b));
    };
    let put_rat = |m: &mut BTreeMap<u16, (u16, u32, Vec<u8>)>, tag: u16, vals: &[(u32, u32)]| {
        let mut b = Vec::with_capacity(vals.len() * 8);
        for &(n, d) in vals {
            b.extend_from_slice(&n.to_le_bytes());
            b.extend_from_slice(&d.to_le_bytes());
        }
        m.insert(tag, (5, vals.len() as u32, b));
    };
    let put_srat = |m: &mut BTreeMap<u16, (u16, u32, Vec<u8>)>, tag: u16, vals: &[(i32, i32)]| {
        let mut b = Vec::with_capacity(vals.len() * 8);
        for &(n, d) in vals {
            b.extend_from_slice(&n.to_le_bytes());
            b.extend_from_slice(&d.to_le_bytes());
        }
        m.insert(tag, (10, vals.len() as u32, b));
    };

    put_long(&mut entries, 254, &[0]);
    put_long(&mut entries, 256, &[w as u32]);
    put_long(&mut entries, 257, &[h as u32]);
    put_short(&mut entries, 258, &[16]);
    put_short(&mut entries, 259, &[1]);
    put_short(&mut entries, 262, &[32803]);
    put_ascii(&mut entries, 271, spec.make);
    put_ascii(&mut entries, 272, spec.model);
    put_long(&mut entries, 273, &[0]);
    put_short(&mut entries, 274, &[1]);
    put_short(&mut entries, 277, &[1]);
    put_long(&mut entries, 278, &[h as u32]);
    put_long(&mut entries, 279, &[pixels.len() as u32]);
    put_short(&mut entries, 284, &[1]);
    put_short(&mut entries, 33421, &[2, 2]);
    entries.insert(33422, (1, 4, pattern.dng_cfa_pattern().to_vec()));
    put_long(&mut entries, 34665, &[0]);
    entries.insert(50706, (1, 4, vec![1, 4, 0, 0]));
    entries.insert(50707, (1, 4, vec![1, 1, 0, 0]));
    put_ascii(&mut entries, 50708, &format!("{} {}", spec.make, spec.model));
    put_short(&mut entries, 50713, &[1, 1]);
    put_long(&mut entries, 50714, &[bl as u32]);
    put_long(&mut entries, 50717, &[wl as u32]);
    let cm: [f32; 9] = [
        0.6722, -0.0635, -0.0963, -0.4287, 1.2460, 0.2028, -0.0908, 0.2162, 0.5668,
    ];
    let cm_rat: Vec<(i32, i32)> = cm
        .iter()
        .map(|&v| ((v * 10_000.0).round() as i32, 10_000))
        .collect();
    put_srat(&mut entries, 50721, &cm_rat);
    put_rat(&mut entries, 50728, &[(500_000, 1_000_000), (1_000_000, 1_000_000), (650_000, 1_000_000)]);
    put_short(&mut entries, 50778, &[21]);

    let mut exif: BTreeMap<u16, (u16, u32, Vec<u8>)> = BTreeMap::new();
    put_rat(&mut exif, 33434, &[spec.exposure_time]);
    put_rat(&mut exif, 33437, &[spec.f_number]);
    put_short(&mut exif, 34855, &[spec.iso]);
    exif.insert(36864, (7, 4, b"0230".to_vec()));
    put_ascii(&mut exif, 36867, "2026:12:27 12:00:00");
    put_rat(&mut exif, 37386, &[spec.focal_length]);
    put_ascii(&mut exif, 42036, spec.lens);

    let align4 = |n: usize| (n + 3) & !3;
    let ifd_size = |m: &BTreeMap<u16, (u16, u32, Vec<u8>)>| {
        let mut s = 2 + m.len() * 12 + 4;
        for (_, _, b) in m.values() {
            if b.len() > 4 {
                s = align4(s) + b.len();
            }
        }
        s
    };

    let ifd0_off = 8usize;
    let exif_off = align4(ifd0_off + ifd_size(&entries));
    let pix_off = align4(exif_off + ifd_size(&exif));
    put_long(&mut entries, 34665, &[exif_off as u32]);
    put_long(&mut entries, 273, &[pix_off as u32]);

    let serialize_ifd = |m: &BTreeMap<u16, (u16, u32, Vec<u8>)>, base: usize| -> Vec<u8> {
        let mut table = Vec::with_capacity(2 + m.len() * 12 + 4);
        table.extend_from_slice(&(m.len() as u16).to_le_bytes());
        let mut extra = Vec::new();
        let data_base = base + 2 + m.len() * 12 + 4;
        for (&tag, (ft, cnt, bytes)) in m {
            table.extend_from_slice(&tag.to_le_bytes());
            table.extend_from_slice(&ft.to_le_bytes());
            table.extend_from_slice(&cnt.to_le_bytes());
            if bytes.len() <= 4 {
                let mut inline = [0u8; 4];
                inline[..bytes.len()].copy_from_slice(bytes);
                table.extend_from_slice(&inline);
            } else {
                while !((data_base + extra.len()).is_multiple_of(4)) {
                    extra.push(0);
                }
                let ptr = (data_base + extra.len()) as u32;
                table.extend_from_slice(&ptr.to_le_bytes());
                extra.extend_from_slice(bytes);
            }
        }
        table.extend_from_slice(&0u32.to_le_bytes());
        table.extend_from_slice(&extra);
        table
    };

    let mut f = File::create(path)?;
    f.write_all(&[b'I', b'I', 42, 0, 8, 0, 0, 0])?;
    let b0 = serialize_ifd(&entries, ifd0_off);
    f.write_all(&b0)?;
    let cur = ifd0_off + b0.len();
    if exif_off > cur {
        f.write_all(&vec![0u8; exif_off - cur])?;
    }
    let be = serialize_ifd(&exif, exif_off);
    f.write_all(&be)?;
    let cur = exif_off + be.len();
    if pix_off > cur {
        f.write_all(&vec![0u8; pix_off - cur])?;
    }
    f.write_all(&pixels)?;
    Ok(())
}
