//! Check the runtime's CPU baseline before executing it, including System's
//! automatic profile query. Custom builds may target a different baseline.
use std::io::{self, Read};
use std::path::Path;

const V3_MARKER: &[u8] = b"BUHLO-CPU:x86-64-v3;";
const LEGACY_V3_MARKER: &[u8] = b"VODKA-CPU:x86-64-v3;";
const ZNVER4_MARKER: &[u8] = b"BUHLO-CPU:znver4;";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Baseline {
    None,
    V3,
    Znver4,
}

#[cfg(target_arch = "x86_64")]
fn unavailable_v3() -> Vec<&'static str> {
    // Matches rustc --print cfg -C target-cpu=x86-64-v3 over the x64 baseline.
    // Rust checks usable AVX state, including operating system support.
    macro_rules! detect {
        ($($feature:tt),+) => {
            [$(($feature, std::is_x86_feature_detected!($feature))),+]
        };
    }
    detect!(
        "avx2",
        "avx",
        "bmi1",
        "bmi2",
        "f16c",
        "fma",
        "lzcnt",
        "movbe",
        "xsave",
        "sse3",
        "ssse3",
        "sse4.1",
        "sse4.2",
        "popcnt",
        "cmpxchg16b"
    )
    .into_iter()
    .filter_map(|(name, present)| (!present).then_some(name))
    .collect()
}

#[cfg(target_arch = "x86_64")]
fn unavailable_znver4() -> Vec<&'static str> {
    let mut missing = unavailable_v3();
    for (name, present) in [
        ("avx512f", std::is_x86_feature_detected!("avx512f")),
        ("avx512bw", std::is_x86_feature_detected!("avx512bw")),
        ("avx512dq", std::is_x86_feature_detected!("avx512dq")),
        ("avx512vl", std::is_x86_feature_detected!("avx512vl")),
        ("avx512vbmi", std::is_x86_feature_detected!("avx512vbmi")),
        ("avx512vbmi2", std::is_x86_feature_detected!("avx512vbmi2")),
        ("avx512vnni", std::is_x86_feature_detected!("avx512vnni")),
    ] {
        if !present {
            missing.push(name);
        }
    }
    missing
}

#[cfg(not(target_arch = "x86_64"))]
fn unavailable_v3() -> Vec<&'static str> {
    // A translated Windows x64 process may expose different capabilities.
    Vec::new()
}

#[cfg(not(target_arch = "x86_64"))]
fn unavailable_znver4() -> Vec<&'static str> {
    Vec::new()
}

fn inspect_baseline(mut reader: impl Read) -> io::Result<Baseline> {
    // Keep the tail of every read so even a split marker can be recognized.
    let mut buf = vec![0; 64 * 1024];
    let mut carry = 0;
    let max_len = V3_MARKER.len().max(ZNVER4_MARKER.len());
    loop {
        let n = reader.read(&mut buf[carry..])?;
        if n == 0 {
            return Ok(Baseline::None);
        }
        let end = carry + n;
        if buf[..end]
            .windows(ZNVER4_MARKER.len())
            .any(|bytes| bytes == ZNVER4_MARKER)
        {
            return Ok(Baseline::Znver4);
        }
        if buf[..end]
            .windows(V3_MARKER.len())
            .any(|bytes| bytes == V3_MARKER || bytes == LEGACY_V3_MARKER)
        {
            return Ok(Baseline::V3);
        }
        carry = end.min(max_len - 1);
        buf.copy_within(end - carry..end, 0);
    }
}

fn check(
    missing_v3: &[&str],
    missing_znver4: &[&str],
    inspect: impl FnOnce() -> io::Result<Baseline>,
) -> Option<String> {
    // Skip disk access on supported CPUs. A missing or unreadable executable
    // should surface the existing path error, never a speculated CPU failure.
    if missing_v3.is_empty() && missing_znver4.is_empty() {
        return None;
    }
    match inspect().unwrap_or(Baseline::None) {
        Baseline::Znver4 if !missing_znver4.is_empty() => Some(format!(
            "This build needs an AMD Zen 4 (Ryzen 7000/7800X3D) or AVX-512 CPU. Unavailable features: {}.",
            missing_znver4.join(", ").to_ascii_uppercase()
        )),
        Baseline::V3 if !missing_v3.is_empty() => Some(format!(
            "This build needs an x86-64-v3 CPU. Unavailable features: {}.",
            missing_v3.join(", ").to_ascii_uppercase()
        )),
        _ => None,
    }
}

pub fn incompatibility(exe: &Path) -> Option<String> {
    check(&unavailable_v3(), &unavailable_znver4(), || {
        inspect_baseline(std::fs::File::open(exe)?)
    })
}

pub fn incompatibility_bytes(bytes: &[u8]) -> Option<String> {
    check(&unavailable_v3(), &unavailable_znver4(), || {
        inspect_baseline(bytes)
    })
}

/// True when the current host CPU supports the Zen 4 / AVX-512 release target
/// (`buhlo-7800x3d-rtx5080-win64.zip`).
pub fn supports_znver4() -> bool {
    unavailable_znver4().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_cpu_only_blocks_identified_v3_and_znver4_runners() {
        assert_eq!(
            check(&["avx2", "bmi1"], &["avx2", "bmi1", "avx512f"], || inspect_baseline(V3_MARKER)).as_deref(),
            Some("This build needs an x86-64-v3 CPU. Unavailable features: AVX2, BMI1.")
        );
        assert_eq!(
            check(&["avx2", "bmi1"], &["avx2", "bmi1", "avx512f"], || inspect_baseline(LEGACY_V3_MARKER)).as_deref(),
            Some("This build needs an x86-64-v3 CPU. Unavailable features: AVX2, BMI1.")
        );
        assert_eq!(
            check(&[], &["avx512f", "avx512bw"], || inspect_baseline(ZNVER4_MARKER)).as_deref(),
            Some("This build needs an AMD Zen 4 (Ryzen 7000/7800X3D) or AVX-512 CPU. Unavailable features: AVX512F, AVX512BW.")
        );
        assert!(check(&[], &["avx512f"], || inspect_baseline(V3_MARKER)).is_none());
        assert!(check(&["bmi2"], &["bmi2"], || inspect_baseline(&b"BUHLO-CPU:x86-64-v2;"[..])).is_none());
        assert!(check(&["avx2"], &["avx2"], || Err(io::ErrorKind::PermissionDenied.into())).is_none());
        assert!(check(&[], &[], || panic!("checked a supported CPU")).is_none());
    }

    #[test]
    fn recognizes_markers_crossing_a_read_boundary() {
        let mut bytes = vec![0; 64 * 1024 - 4];
        bytes.extend_from_slice(V3_MARKER);
        assert_eq!(inspect_baseline(bytes.as_slice()).unwrap(), Baseline::V3);
        bytes.pop();
        assert_eq!(inspect_baseline(bytes.as_slice()).unwrap(), Baseline::None);

        let mut zn4 = vec![0; 64 * 1024 - 5];
        zn4.extend_from_slice(ZNVER4_MARKER);
        assert_eq!(inspect_baseline(zn4.as_slice()).unwrap(), Baseline::Znver4);
    }
}
