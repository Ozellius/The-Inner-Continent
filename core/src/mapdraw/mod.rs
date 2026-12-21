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

pub mod cells;
mod draw;
pub mod input;
pub mod js;
mod marks;
pub mod season;

pub use draw::{Opts, draw};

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

/// Lossless WebP through libwebp at its default effort (method 4): about a
/// third smaller than the pure-Rust encoder on map tiles.
pub fn encode_webp(w: usize, h: usize, rgb: &[u8]) -> Result<Vec<u8>, String> {
    assert_eq!(rgb.len(), w * h * 3);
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
}
