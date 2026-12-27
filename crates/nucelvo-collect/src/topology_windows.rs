use std::{
    collections::BTreeMap,
    mem::{offset_of, size_of},
    ptr, slice,
};

use nucelvo_core::{Category, Field};
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError},
    System::SystemInformation::{
        GROUP_AFFINITY, GetLogicalProcessorInformationEx, LOGICAL_PROCESSOR_RELATIONSHIP,
        PROCESSOR_RELATIONSHIP, RelationProcessorCore, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
    },
};

const SOURCE: &str = "Win32 · processor core topology";
const PAYLOAD: usize = offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous);
const CLASS: usize = PAYLOAD + offset_of!(PROCESSOR_RELATIONSHIP, EfficiencyClass);
const GROUP_COUNT: usize = PAYLOAD + offset_of!(PROCESSOR_RELATIONSHIP, GroupCount);
const GROUPS: usize = PAYLOAD + offset_of!(PROCESSOR_RELATIONSHIP, GroupMask);
const GROUP_SIZE: usize = size_of::<GROUP_AFFINITY>();
const MASK: usize = offset_of!(GROUP_AFFINITY, Mask);
const GROUP: usize = offset_of!(GROUP_AFFINITY, Group);

pub(super) fn read<T>(
    relation: LOGICAL_PROCESSOR_RELATIONSHIP,
    parse: fn(&[u8]) -> Option<T>,
) -> Option<T> {
    let mut length = 0;
    // SAFETY: Windows writes the required byte length when queried with a null buffer.
    if unsafe { GetLogicalProcessorInformationEx(relation, ptr::null_mut(), &mut length) } != 0
        || unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER
    {
        return None;
    }
    // Retry once if the size changes between the query and collection.
    for _ in 0..2 {
        if !(8..=1_048_576).contains(&length) {
            return None;
        }
        let mut buffer = vec![0_u64; (length as usize).div_ceil(size_of::<u64>())];
        // SAFETY: The aligned writable allocation holds at least length bytes.
        if unsafe {
            GetLogicalProcessorInformationEx(relation, buffer.as_mut_ptr().cast(), &mut length)
        } != 0
        {
            if length as usize > buffer.len() * size_of::<u64>() {
                return None;
            }
            // SAFETY: The returned byte count is within the initialized allocation.
            let bytes = unsafe { slice::from_raw_parts(buffer.as_ptr().cast(), length as usize) };
            return parse(bytes);
        }
        if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
            return None;
        }
    }
    None
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    cores: u64,
    threads: u64,
    smt_cores: u64,
}

fn parse_cores(mut bytes: &[u8]) -> Option<BTreeMap<u8, Counts>> {
    let mut classes = BTreeMap::<u8, Counts>::new();
    let mut seen = BTreeMap::<u16, usize>::new();
    while !bytes.is_empty() {
        let header = bytes.first_chunk::<8>()?;
        let relation = i32::from_le_bytes(header[..4].try_into().ok()?);
        let length = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
        if relation != RelationProcessorCore || length < GROUPS + GROUP_SIZE {
            return None;
        }
        let (entry, rest) = bytes.split_at_checked(length)?;
        let count = u16::from_le_bytes(entry[GROUP_COUNT..GROUP_COUNT + 2].try_into().ok()?);
        let end = GROUPS + usize::from(count) * GROUP_SIZE;
        let groups = entry.get(GROUPS..end)?;
        let mut threads = 0;
        for item in groups.as_chunks::<GROUP_SIZE>().0 {
            let mask = usize::from_le_bytes(item[MASK..MASK + size_of::<usize>()].try_into().ok()?);
            let group = u16::from_le_bytes(item[GROUP..GROUP + 2].try_into().ok()?);
            let used = seen.entry(group).or_default();
            if mask == 0 || *used & mask != 0 {
                return None;
            }
            *used |= mask;
            threads += u64::from(mask.count_ones());
        }
        if threads == 0 {
            return None;
        }
        let counts = classes.entry(entry[CLASS]).or_default();
        counts.cores += 1;
        counts.threads += threads;
        counts.smt_cores += u64::from(threads > 1);
        bytes = rest;
    }
    (!classes.is_empty()).then_some(classes)
}

pub(super) fn fields() -> Vec<Field> {
    let Some(classes) = read(RelationProcessorCore, parse_cores) else {
        return Vec::new();
    };
    core_fields(&classes)
}

fn core_fields(classes: &BTreeMap<u8, Counts>) -> Vec<Field> {
    let field = |device, key, labels, value| {
        Field::text(Category::Cpu, device, key, labels, None, SOURCE).number(Some(value), "")
    };
    let mut fields = vec![
        field(
            0,
            "physical_cores",
            ("Physical cores", "Núcleos físicos"),
            classes.values().map(|count| count.cores).sum(),
        ),
        field(
            0,
            "smt_cores",
            (
                "Cores with multiple threads",
                "Núcleos com múltiplas threads",
            ),
            classes.values().map(|count| count.smt_cores).sum(),
        ),
    ];
    if classes.len() > 1 {
        for (&class, count) in classes.iter().rev() {
            let device = usize::from(class) + 1;
            fields.extend([
                field(
                    device,
                    "core_efficiency_class",
                    ("Efficiency class ID", "ID da classe de eficiência"),
                    u64::from(class),
                ),
                field(
                    device,
                    "core_efficiency_cores",
                    ("Physical cores in class", "Núcleos físicos na classe"),
                    count.cores,
                ),
                field(
                    device,
                    "core_efficiency_threads",
                    (
                        "Logical processors in class",
                        "Processadores lógicos na classe",
                    ),
                    count.threads,
                ),
            ]);
        }
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucelvo_core::Value;

    fn core(class: u8, group: u16, mask: usize) -> Vec<u8> {
        let length = GROUPS + GROUP_SIZE;
        let mut bytes = vec![0; length];
        bytes[..4].copy_from_slice(&RelationProcessorCore.to_le_bytes());
        bytes[4..8].copy_from_slice(&(length as u32).to_le_bytes());
        bytes[CLASS] = class;
        bytes[GROUP_COUNT..GROUP_COUNT + 2].copy_from_slice(&1_u16.to_le_bytes());
        bytes[GROUPS + MASK..GROUPS + MASK + size_of::<usize>()]
            .copy_from_slice(&mask.to_le_bytes());
        bytes[GROUPS + GROUP..GROUPS + GROUP + 2].copy_from_slice(&group.to_le_bytes());
        bytes
    }

    #[test]
    fn counts_hybrid_classes_across_processor_groups_without_double_counting() {
        let mut bytes = core(2, 0, 0b11);
        bytes.extend(core(2, 0, 0b1100));
        bytes.extend(core(0, 1, 0b10));
        let classes = parse_cores(&bytes).unwrap();
        assert_eq!(
            classes[&2],
            Counts {
                cores: 2,
                threads: 4,
                smt_cores: 2
            }
        );
        assert_eq!(
            classes[&0],
            Counts {
                cores: 1,
                threads: 1,
                smt_cores: 0
            }
        );
        let fields = core_fields(&classes);
        assert_eq!(fields.len(), 8);
        assert!(matches!(fields[0].value, Some(Value::Number(3))));
        assert!(matches!(fields[1].value, Some(Value::Number(2))));
        assert!(parse_cores(&bytes[..bytes.len() - 1]).is_none());
        bytes.extend(core(0, 1, 0b10));
        assert!(parse_cores(&bytes).is_none());
    }

    #[test]
    fn homogeneous_processor_has_core_totals_without_class_sections() {
        let classes = parse_cores(&core(0, 0, 1)).unwrap();
        let fields = core_fields(&classes);
        assert_eq!(fields.len(), 2);
        assert!(matches!(fields[1].value, Some(Value::Number(0))));
    }
}
