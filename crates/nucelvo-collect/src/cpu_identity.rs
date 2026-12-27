use std::arch::{is_x86_feature_detected, x86_64::__cpuid};

use nucelvo_core::{Category, Field};

pub(super) fn fields() -> Vec<Field> {
    let vendor = __cpuid(0);
    let version = (vendor.eax >= 1).then(|| __cpuid(1).eax);
    let vendor = [vendor.ebx, vendor.edx, vendor.ecx]
        .map(u32::to_le_bytes)
        .concat();
    let vendor = String::from_utf8(vendor).ok().filter(|value| {
        value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b' ')
    });
    let identity =
        |key, labels, value| Field::text(Category::Cpu, 0, key, labels, value, "x86 · CPUID");
    let mut fields = vec![identity(
        "cpuid_vendor",
        ("CPU vendor ID", "ID do fabricante da CPU"),
        vendor,
    )];
    let signature = version.map(signature);
    for (key, labels, value) in [
        (
            "cpuid_family",
            ("CPU family", "Família da CPU"),
            signature.map(|value| value.0),
        ),
        (
            "cpuid_model",
            ("CPU model ID", "ID do modelo da CPU"),
            signature.map(|value| value.1),
        ),
        (
            "cpuid_stepping",
            ("CPU stepping", "Stepping da CPU"),
            signature.map(|value| value.2),
        ),
    ] {
        fields.push(identity(key, labels, None).number(value.map(u64::from), ""));
    }
    let features = [
        ("SSE", is_x86_feature_detected!("sse")),
        ("SSE2", is_x86_feature_detected!("sse2")),
        ("SSE3", is_x86_feature_detected!("sse3")),
        ("SSSE3", is_x86_feature_detected!("ssse3")),
        ("SSE4.1", is_x86_feature_detected!("sse4.1")),
        ("SSE4.2", is_x86_feature_detected!("sse4.2")),
        ("AVX", is_x86_feature_detected!("avx")),
        ("AVX2", is_x86_feature_detected!("avx2")),
        ("AVX-512F", is_x86_feature_detected!("avx512f")),
        ("FMA", is_x86_feature_detected!("fma")),
        ("BMI1", is_x86_feature_detected!("bmi1")),
        ("BMI2", is_x86_feature_detected!("bmi2")),
        ("AES-NI", is_x86_feature_detected!("aes")),
        ("SHA", is_x86_feature_detected!("sha")),
        ("POPCNT", is_x86_feature_detected!("popcnt")),
    ]
    .into_iter()
    .filter_map(|(name, available)| available.then_some(name))
    .collect::<Vec<_>>();
    fields.push(Field::text(
        Category::Cpu,
        0,
        "cpu_instruction_sets",
        (
            "Available instruction extensions",
            "Extensões de instruções disponíveis",
        ),
        Some(features.join(", ")),
        "Rust · x86 feature detection",
    ));
    fields
}

fn signature(bits: u32) -> (u32, u32, u32) {
    let base_family = (bits >> 8) & 0xf;
    let base_model = (bits >> 4) & 0xf;
    let family = if base_family == 0xf {
        base_family + ((bits >> 20) & 0xff)
    } else {
        base_family
    };
    let model = if matches!(base_family, 6 | 0xf) {
        base_model | (((bits >> 16) & 0xf) << 4)
    } else {
        base_model
    };
    (family, model, bits & 0xf)
}

#[test]
fn decodes_base_and_extended_processor_signatures() {
    assert_eq!(signature(0x0000_052b), (5, 2, 11));
    assert_eq!(signature(0x0009_06e9), (6, 158, 9));
    assert_eq!(signature(0x00a2_0f12), (25, 33, 2));
}
