//! Bounded per-thread lookup adapted from Bud-Open (LarpCity #1279,
//! 1b3a83d589b9) via ka1qux/clancy-larp 072268e50d1a. Opt in with
//! `LARP_TEXTURE_AT_CACHE=1`.
//!
//! Only [`super::PLACED_TEXTURES`] qualifies. Each entry stores a cloned
//! `Arc<Held>` so a reader thread retains strong COM ownership of the placed
//! `Resource` even if [`invalidate`] and `release_placed_range` concurrently
//! evict the shared table entry on another thread.

use std::cell::RefCell;
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};

use super::Held;
use crate::host::FastMap;

static GENERATION: AtomicU64 = AtomicU64::new(0);

pub(super) fn invalidate() {
    GENERATION.fetch_add(1, Ordering::Release);
}

fn requested(raw: Option<&str>) -> bool {
    raw.is_some_and(|raw| {
        let s = raw.trim();
        s == "1" || s.eq_ignore_ascii_case("on") || s.eq_ignore_ascii_case("true")
    })
}

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| requested(std::env::var("LARP_TEXTURE_AT_CACHE").ok().as_deref()))
}

type Entries = FastMap<(u64, [u32; 14]), Arc<Held>>;
const LIMIT: usize = 16_384;

thread_local! {
    static LOCAL: RefCell<(u64, Entries)> = RefCell::new((0, Entries::default()));
}

pub(super) fn lookup(
    address: u64,
    key: &[u32; 14],
    table: impl FnOnce(u64, &[u32; 14]) -> Option<Arc<Held>>,
) -> Option<Arc<Held>> {
    let generation = GENERATION.load(Ordering::Acquire);
    // If thread-local storage is being torn down, use the shared table alone.
    if let Ok(Some(found)) = LOCAL.try_with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.0 != generation {
            cache.1.clear();
            cache.0 = generation;
            return None;
        }
        cache.1.get(&(address, *key)).cloned()
    }) {
        return Some(found);
    }
    // Drop the borrow before going through the driver and creation callbacks.
    // Publish only once all initialization under the table lock has finished.
    let found = table(address, key)?;
    if !found.get().is_null() {
        let _ = LOCAL.try_with(|cache| {
            let mut cache = cache.borrow_mut();
            let now = GENERATION.load(Ordering::Acquire);
            if cache.0 != now || cache.1.len() >= LIMIT {
                cache.1.clear();
                cache.0 = now;
            }
            cache.1.insert((address, *key), Arc::clone(&found));
        });
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::placed_desc_key;

    #[test]
    fn explicit_opt_in_only() {
        for off in [
            None,
            Some(""),
            Some("off"),
            Some("0"),
            Some("false"),
            Some("typo"),
        ] {
            assert!(!requested(off));
        }
        for on in [" 1 ", "ON", "True"] {
            assert!(requested(Some(on)));
        }
    }

    #[test]
    fn canonical_hits_retry_failures_and_distinguish_address_and_description() {
        // Use a fresh TLS lifetime for synthetic identities that must never
        // escape into another test. No pointer in these tests is dereferenced.
        std::thread::spawn(|| {
            let first = Arc::new(Held::synthetic_for_test(0x1000));
            let other = Arc::new(Held::synthetic_for_test(0x2000));
            let null_held = Arc::new(Held::synthetic_for_test(0));
            let mut desc = [3; 14];
            let key = placed_desc_key(&desc);
            assert!(lookup(7, &key, |_, _| None).is_none());
            assert!(
                lookup(7, &key, |_, _| Some(Arc::clone(&null_held)))
                    .unwrap()
                    .get()
                    .is_null()
            );
            assert_eq!(
                lookup(7, &key, |_, _| Some(Arc::clone(&first))).unwrap().get(),
                first.get()
            );
            desc[1] = 8;
            desc[13] = 9;
            assert_eq!(
                lookup(7, &placed_desc_key(&desc), |_, _| unreachable!()).unwrap().get(),
                first.get()
            );
            assert_eq!(
                lookup(8, &key, |_, _| Some(Arc::clone(&other))).unwrap().get(),
                other.get()
            );
            desc[2] += 1;
            assert_eq!(
                lookup(7, &placed_desc_key(&desc), |_, _| Some(Arc::clone(&other))).unwrap().get(),
                other.get()
            );
        })
        .join()
        .unwrap();
    }

    #[test]
    fn misses_allow_nested_lookup_and_remain_bounded() {
        std::thread::spawn(|| {
            let key = [0; 14];
            let id = Arc::new(Held::synthetic_for_test(0x1000));
            let nested = lookup(1, &key, |_, _| lookup(2, &key, |_, _| Some(Arc::clone(&id))));
            assert_eq!(nested.unwrap().get(), id.get());
            for addr in 3..=LIMIT as u64 {
                assert_eq!(
                    lookup(addr, &key, |_, _| Some(Arc::clone(&id))).unwrap().get(),
                    id.get()
                );
            }
            LOCAL.with(|map| assert_eq!(map.borrow().1.len(), LIMIT));
            assert_eq!(
                lookup(0, &key, |_, _| Some(Arc::clone(&id))).unwrap().get(),
                id.get()
            );
            LOCAL.with(|map| assert_eq!(map.borrow().1.len(), 1));
            assert!(lookup(1, &key, |_, _| None).is_none());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn generation_invalidation_evicts_tls_while_cloned_arc_stays_alive() {
        std::thread::spawn(|| {
            let key = [1; 14];
            let initial = Arc::new(Held::synthetic_for_test(0x1000));
            let replacement = Arc::new(Held::synthetic_for_test(0x2000));
            let reader_hold = lookup(42, &key, |_, _| Some(Arc::clone(&initial))).unwrap();
            assert_eq!(Arc::strong_count(&initial), 3); // `initial` + TLS + `reader_hold`
            drop(initial);
            invalidate();
            let after = lookup(42, &key, |_, _| Some(Arc::clone(&replacement))).unwrap();
            assert_eq!(after.get(), replacement.get());
            // The in-flight reader still holds a valid strong reference after TLS eviction.
            assert_eq!(Arc::strong_count(&reader_hold), 1);
            assert_eq!(reader_hold.get(), std::ptr::without_provenance(0x1000));
        })
        .join()
        .unwrap();
    }
}
