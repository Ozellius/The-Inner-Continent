//! The map drawing (M1 gate; user, 20 and 21 Dec, TRANSMISSION 459 and 460): the 1 m per pixel
//! map drawn from the 20 m cells of a square of tiles, in the core. A faithful port of the
//! review drawing in tools/parity (cover_draw.mjs, season.mjs, the map branch of tiles.mjs),
//! checked against it pixel by pixel (`worldgen draw --exact`, tools/parity/draw_parity.py).
//! Outside that check the edge noises and world positions are anchored to the world, so squares
//! drawn apart with a margin join (`worldgen draw-world`).

// A faithful port first: the JavaScript's literal constants (6.283, 0.7071) stay as they are
// (the named constants would change pixels), min().max() stays (clamp treats NaN otherwise),
// and index loops follow the JavaScript's.
#![allow(
    clippy::approx_constant,
    clippy::manual_clamp,
    clippy::needless_range_loop
)]

/// Stamp of the code that draws (core/build.rs): a map kept on disk is drawn again when it changes.
pub const STAMP: &str = env!("DRAW_STAMP");

pub mod cells;
mod draw;
pub mod input;
mod join;
pub mod js;
mod marks;
pub mod season;
mod shapes;
mod symbols;
pub mod tint;

pub use draw::{Drawn, Opts, PLANT_BYTES, cliffs, draw, draw_over, plants};

/// Rows `0..n` computed by `f`, on all cores when `par` (the rows must not depend on each
/// other), joined in order.
pub(crate) fn rows<T: Send>(n: usize, par: bool, f: impl Fn(usize) -> Vec<T> + Sync) -> Vec<T> {
    let idx: Vec<usize> = (0..n).collect();
    let parts: Vec<Vec<T>> = if par {
        crate::sites::par::par_map(&idx, |&y| f(y))
    } else {
        idx.iter().map(|&y| f(y)).collect()
    };
    parts.into_iter().flatten().collect()
}

/// A picture of `px` x `px` values whose rows of the window `w` (x0, y0, x1, y1) `f` fills in
/// place, on all cores when `par`; `blank` elsewhere.
pub(crate) fn fill<T: Copy + Send + Sync>(
    px: usize,
    par: bool,
    w: [usize; 4],
    blank: T,
    f: impl Fn(usize, &mut [T]) + Sync,
) -> Vec<T> {
    let mut out = vec![blank; px * px];
    let rows = out.chunks_mut(px).enumerate().take(w[3]).skip(w[1]);
    if par {
        let left = std::sync::Mutex::new(rows);
        let threads = std::thread::available_parallelism().map_or(4, |v| v.get());
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        // (a thread that fell takes the others down with it: `scope`)
                        let next = left.lock().unwrap_or_else(|e| e.into_inner()).next();
                        let Some((y, row)) = next else { break };
                        f(y, row);
                    }
                });
            }
        });
    } else {
        rows.for_each(|(y, row)| f(y, row));
    }
    out
}

/// Phase timings on stderr when MAPDRAW_TIME is set (for the speed work).
pub(crate) struct Tick(std::time::Instant, bool);
impl Tick {
    pub(crate) fn new() -> Self {
        Tick(
            std::time::Instant::now(),
            std::env::var_os("MAPDRAW_TIME").is_some(),
        )
    }
    pub(crate) fn at(&mut self, what: &str) {
        if self.1 {
            eprintln!("  {what:24} {:7.3} s", self.0.elapsed().as_secs_f64());
            self.0 = std::time::Instant::now();
        }
    }
}
pub use input::Cover;
pub use season::Season;

/// Writes RGB pixels as a PNG.
pub fn write_png(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(rgb).map_err(|e| e.to_string())
}

/// Writes RGB pixels as a lossless WebP (the same pixels as the PNG; user, 21 Dec).
pub fn write_webp(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) -> Result<(), String> {
    let bytes = encode_webp(w, h, rgb)?;
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The largest side WebP holds, in pixels.
pub const WEBP_MAX: usize = 16383;

/// Lossless WebP through libwebp at its default effort (method 4): about a
/// third smaller than the pure-Rust encoder on map tiles.
pub fn encode_webp(w: usize, h: usize, rgb: &[u8]) -> Result<Vec<u8>, String> {
    assert_eq!(rgb.len(), w * h * 3);
    if w > WEBP_MAX || h > WEBP_MAX {
        return Err(format!(
            "a WebP picture is at most {WEBP_MAX} px a side ({w} x {h} asked): write it in sheets or as PNG"
        ));
    }
    let mut out: *mut u8 = std::ptr::null_mut();
    // SAFETY: `rgb` holds w*h*3 bytes with stride w*3; libwebp allocates
    // `out`, which is copied then freed with WebPFree.
    unsafe {
        let n = libwebp_sys::WebPEncodeLosslessRGB(
            rgb.as_ptr(),
            w as i32,
            h as i32,
            (w * 3) as i32,
            &mut out,
        );
        if n == 0 || out.is_null() {
            return Err("libwebp could not encode the picture".into());
        }
        let v = std::slice::from_raw_parts(out, n).to_vec();
        libwebp_sys::WebPFree(out.cast());
        Ok(v)
    }
}

/// Writes a picture and how much of each pixel its symbols hide (`draw_over`) as one lossless
/// WebP: the cover is the transparency, never a full one (WebP drops the colour under it).
pub fn write_webp_over(
    path: &std::path::Path,
    w: usize,
    h: usize,
    rgb: &[u8],
    over: &[u8],
) -> Result<(), String> {
    assert_eq!((rgb.len(), over.len()), (w * h * 3, w * h));
    let px: Vec<u8> = rgb
        .as_chunks::<3>()
        .0
        .iter()
        .zip(over)
        .flat_map(|(c, &o)| [c[0], c[1], c[2], 255 - (u16::from(o) * OVER / 255) as u8])
        .collect();
    let mut out: *mut u8 = std::ptr::null_mut();
    // SAFETY: as in `encode_webp`, with 4 bytes a pixel.
    let bytes = unsafe {
        let n = libwebp_sys::WebPEncodeLosslessRGBA(
            px.as_ptr(),
            w as i32,
            h as i32,
            (w * 4) as i32,
            &mut out,
        );
        if n == 0 || out.is_null() {
            return Err("libwebp could not encode the picture".into());
        }
        let v = std::slice::from_raw_parts(out, n).to_vec();
        libwebp_sys::WebPFree(out.cast());
        v
    };
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The transparency of a pixel its symbols hide whole (client/src/skymap.ts reads it back).
const OVER: u16 = 200;

/// Writes a square px × px picture as cnt × cnt WebP sheets of at most `most` px a side,
/// `<stem>_<column>_<row>.webp` (the paper map of a world over 327 km); returns (cnt, side).
pub fn write_webp_sheets(
    stem: &std::path::Path,
    px: usize,
    rgb: &[u8],
    most: usize,
) -> Result<(usize, usize), String> {
    let cnt = px.div_ceil(most);
    let side = px.div_ceil(cnt);
    for sj in 0..cnt {
        for si in 0..cnt {
            let (x0, y0) = (si * side, sj * side);
            let (w, h) = (side.min(px - x0), side.min(px - y0));
            let mut buf = Vec::with_capacity(w * h * 3);
            for y in y0..y0 + h {
                buf.extend_from_slice(&rgb[(y * px + x0) * 3..(y * px + x0 + w) * 3]);
            }
            let f = format!("{}_{si}_{sj}.webp", stem.display());
            write_webp(std::path::Path::new(&f), w, h, &buf)?;
        }
    }
    Ok((cnt, side))
}

/// Decodes a WebP file back to RGB (tests and tile reading).
pub fn read_webp(bytes: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    let mut d =
        image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let (w, h) = d.dimensions();
    let mut buf = vec![0u8; d.output_buffer_size().ok_or("picture too large")?];
    d.read_image(&mut buf).map_err(|e| e.to_string())?;
    if d.has_alpha() {
        buf = buf
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
    }
    Ok((w as usize, h as usize, buf))
}

#[cfg(test)]
mod webp_tests {
    #[test]
    fn lossless_round_trip() {
        let (w, h) = (37, 23);
        let rgb: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 251) as u8).collect();
        let b = super::encode_webp(w, h, &rgb).unwrap();
        assert_eq!(super::read_webp(&b).unwrap(), (w, h, rgb));
    }

    /// The sheets put back side by side give the picture again, and a picture over the WebP
    /// limit is refused with a clear message.
    #[test]
    fn sheets_rebuild_the_picture() {
        let px = 50;
        let rgb: Vec<u8> = (0..px * px * 3).map(|i| (i * 13 % 251) as u8).collect();
        let dir = std::env::temp_dir().join(format!("webp_sheets_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (cnt, side) = super::write_webp_sheets(&dir.join("m"), px, &rgb, 20).unwrap();
        assert_eq!((cnt, side), (3, 17));
        let mut back = vec![0u8; px * px * 3];
        for sj in 0..cnt {
            for si in 0..cnt {
                let b = std::fs::read(dir.join(format!("m_{si}_{sj}.webp"))).unwrap();
                let (w, h, v) = super::read_webp(&b).unwrap();
                for y in 0..h {
                    let q = ((sj * side + y) * px + si * side) * 3;
                    back[q..q + w * 3].copy_from_slice(&v[y * w * 3..(y + 1) * w * 3]);
                }
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(back, rgb);
        let big = super::WEBP_MAX + 1;
        assert!(super::encode_webp(big, 1, &vec![0u8; big * 3]).is_err());
    }
}
