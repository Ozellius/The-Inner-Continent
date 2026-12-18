//! All cores for the finders. The same as `worldgen::detail::par_map`, kept here so the sites
//! code never touches the generator (whose files make the terrain stamp).

use std::sync::atomic::{AtomicUsize, Ordering};

/// Runs `f` on every item on all cores and returns the results in the items' order. `f` must
/// not depend on the order the items run in.
pub fn par_map<I: Sync, T: Send, F: Fn(&I) -> T + Sync>(items: &[I], f: F) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let (f, next) = (&f, &next);
    let threads = std::thread::available_parallelism().map_or(4, |v| v.get());
    let mut parts: Vec<(usize, T)> = Vec::with_capacity(items.len());
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads.min(items.len()).max(1))
            .map(|_| {
                s.spawn(move || {
                    let mut v = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= items.len() {
                            break;
                        }
                        v.push((i, f(&items[i])));
                    }
                    v
                })
            })
            .collect();
        for h in hs {
            match h.join() {
                Ok(v) => parts.extend(v),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
    });
    parts.sort_unstable_by_key(|p| p.0);
    parts.into_iter().map(|p| p.1).collect()
}

/// A height as a key that sorts like the number (for sorting and heaps).
pub fn key(h: f32) -> u32 {
    let b = h.to_bits();
    if b & 0x8000_0000 != 0 {
        !b
    } else {
        b | 0x8000_0000
    }
}

/// The height back from `key`.
pub fn unkey(k: u32) -> f32 {
    f32::from_bits(if k & 0x8000_0000 != 0 {
        k & 0x7fff_ffff
    } else {
        !k
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_sort_like_heights() {
        let hs = [-2.5f32, -0.0, 0.0, 0.001, 1.2, 4.8];
        for w in hs.windows(2) {
            assert!(super::key(w[0]) <= super::key(w[1]));
            assert_eq!(super::unkey(super::key(w[0])), w[0]);
        }
        let v: Vec<u32> = (0..100).collect();
        assert_eq!(super::par_map(&v, |x| x * 2)[57], 114);
    }
}
