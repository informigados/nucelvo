use std::collections::{BTreeMap, BTreeSet};

use nucelvo_core::{Category, Field, State, Value};
use nucelvo_report::{field_display, source_label};

use crate::{OverviewItem, Row, live};

const FIRST_VOLUME: usize = 10_000;

pub fn overview(fields: &[Field], pt: bool, loading: bool) -> Vec<OverviewItem> {
    let read = |category, key| {
        fields
            .iter()
            .find(|field| field.category == category && field.key == key)
    };
    let device_value = |category, keys: &[&str]| {
        let devices = fields
            .iter()
            .filter(|field| {
                field.category == category
                    && (category != Category::Storage || field.device < FIRST_VOLUME)
                    && keys.contains(&field.key)
                    && field.state == State::Ok
                    && (field.unit != "bytes" || matches!(field.value, Some(Value::Number(1..))))
            })
            .map(|field| field.device)
            .collect::<BTreeSet<_>>();
        if devices.len() > 1 {
            let label = match (category, pt) {
                (Category::Graphics, true) => "adaptadores detectados",
                (Category::Graphics, false) => "detected adapters",
                (_, true) => "unidades detectadas",
                (_, false) => "detected drives",
            };
            return Some(format!("{} {label}", devices.len()));
        }
        keys.iter().find_map(|key| {
            fields
                .iter()
                .find(|field| {
                    field.category == category
                        && field.key == *key
                        && devices.contains(&field.device)
                        && field.state == State::Ok
                        && (field.unit != "bytes"
                            || matches!(field.value, Some(Value::Number(1..))))
                })
                .map(|field| field_display(field, pt))
        })
    };
    let shown = |category, key| read(category, key).map(|field| field_display(field, pt));
    let not_ready = if loading {
        State::TemporarilyUnavailable
    } else {
        State::Unsupported
    };
    let item = |category: Category, page, value: Option<String>| OverviewItem {
        page,
        title: category.label(pt).into(),
        value: value.unwrap_or_else(|| not_ready.label(pt).into()).into(),
    };
    vec![
        item(Category::Cpu, 1, shown(Category::Cpu, "model")),
        item(
            Category::Memory,
            2,
            shown(Category::Memory, "physical_memory"),
        ),
        item(
            Category::Graphics,
            4,
            device_value(Category::Graphics, &["model", "pci_id"]),
        ),
        item(
            Category::Storage,
            5,
            device_value(Category::Storage, &["model", "capacity"]),
        ),
        item(
            Category::Board,
            3,
            shown(Category::Board, "model").or_else(|| shown(Category::Board, "board_model")),
        ),
        item(Category::System, 6, shown(Category::System, "os")),
    ]
}

pub fn search_key(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|character| {
            Some(match character {
                'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                '\u{0300}'..='\u{036f}' => return None,
                _ => character,
            })
        })
        .collect()
}

pub fn matches(row: &Row, query: &str) -> bool {
    let fields = [
        row.label.as_str(),
        row.value.as_str(),
        row.detail.as_str(),
        row.group.as_str(),
        row.subgroup.as_str(),
        row.note.as_str(),
    ];
    matches_texts(query, &fields)
}

pub fn matches_texts(query: &str, fields: &[&str]) -> bool {
    if query.is_empty() {
        return true;
    }
    let fields = fields
        .iter()
        .map(|field| search_key(field))
        .collect::<Vec<_>>();
    query
        .split_whitespace()
        .all(|term| fields.iter().any(|field| field.contains(term)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_counts_devices_once_and_excludes_storage_volumes() {
        let field = |category, device, key, value: &str| {
            Field::text(category, device, key, ("", ""), Some(value.into()), "Test")
        };
        let fields = [
            field(Category::Graphics, 0, "model", "Graphics A"),
            field(Category::Graphics, 0, "pci_id", "ab12"),
            field(Category::Graphics, 1, "pci_id", "ab34"),
            field(Category::Storage, 0, "model", "Drive A"),
            field(Category::Storage, FIRST_VOLUME, "model", "Volume label"),
            field(Category::Cpu, 0, "model", "CPU model"),
        ];
        let summary = overview(&fields, true, false);
        assert_eq!(summary[0].value, "CPU model");
        assert_eq!(summary[2].value, "2 adaptadores detectados");
        assert_eq!(summary[3].value, "Drive A");
        assert_eq!(summary[4].value, State::Unsupported.label(true));
        assert_eq!(
            overview(&[], false, true)[4].value,
            State::TemporarilyUnavailable.label(false)
        );
    }

    #[test]
    fn search_accepts_unaccented_words_across_labels_and_values() {
        let row = Row {
            label: "Núcleos físicos".into(),
            value: "6".into(),
            subgroup: "Núcleos e frequências".into(),
            ..Row::default()
        };
        assert!(matches(&row, &search_key("Nucleos 6")));
        assert!(matches(&row, &search_key("frequências")));
        assert!(!matches(&row, &search_key("nucleos 8")));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CpuSection {
    Identification,
    Topology,
    Cache,
    EfficiencyClass,
}

impl CpuSection {
    pub fn for_field(field: &Field) -> Self {
        match field.key {
            "physical_cores" | "logical_processors" | "nominal_clock" | "base_clock"
            | "smt_cores" => Self::Topology,
            "cache"
            | "l1_data_cache"
            | "l1_instruction_cache"
            | "l1_unified_cache"
            | "l2_cache"
            | "l3_cache" => Self::Cache,
            key if key.starts_with("core_efficiency_") => Self::EfficiencyClass,
            _ => Self::Identification,
        }
    }

    pub fn label(self, pt: bool) -> &'static str {
        let (en, br) = match self {
            Self::Identification => ("Identification", "Identificação"),
            Self::Topology => ("Cores and clocks", "Núcleos e frequências"),
            Self::Cache => ("Cache", "Cache"),
            Self::EfficiencyClass => ("", ""),
        };
        if pt { br } else { en }
    }
}

pub fn drive(field: &Field) -> usize {
    if field.device < FIRST_VOLUME {
        field.device
    } else {
        field.storage_parent.unwrap_or(usize::MAX)
    }
}

pub fn drives(fields: &[Field], pt: bool) -> BTreeMap<usize, String> {
    let mut drives = BTreeMap::new();
    for field in fields
        .iter()
        .filter(|field| field.category == Category::Storage)
    {
        let id = drive(field);
        if field.device < FIRST_VOLUME
            && field.key == "model"
            && let Some(Value::Text(name)) = &field.value
        {
            let prefix = if pt { "Unidade" } else { "Drive" };
            drives.insert(id, format!("{prefix} {} · {}", id + 1, name.trim()));
        } else {
            drives.entry(id).or_insert_with(|| {
                if id == usize::MAX {
                    if pt {
                        "Outros volumes"
                    } else {
                        "Other volumes"
                    }
                    .into()
                } else {
                    let prefix = if pt { "Unidade" } else { "Drive" };
                    format!("{prefix} {}", id + 1)
                }
            });
        }
    }
    drives
}

pub fn row(field: &Field, pt: bool) -> Row {
    let warning = field.key == "drive_health"
        && matches!(field.value.as_ref(), Some(Value::Text(value)) if value == "alert")
        || field.key == "ssd_endurance_used"
            && matches!(field.value.as_ref(), Some(Value::Number(value)) if *value >= 100)
        || field.key == "memory_diagnostic_status"
            && matches!(field.value.as_ref(), Some(Value::Text(value)) if value == "errors_reported")
        || matches!(
            field.key,
            "memory_diagnostic_corrected" | "memory_diagnostic_uncorrected"
        ) && matches!(field.value.as_ref(), Some(Value::Number(value)) if *value > 0);
    Row {
        label: field.label(pt).into(),
        value: field_display(field, pt).into(),
        detail: source_label(field.source, pt).into(),
        group: field.group(pt).into(),
        note: note(field.key, pt).into(),
        copyable: field.state == State::Ok,
        warning,
        glyph: if warning {
            19
        } else if field.unit == "°C" {
            live::HEAT_ICON
        } else if field.key == "battery_charge" {
            20
        } else if field.unit == "%" {
            live::PERCENT_ICON
        } else {
            0
        },
        ..Default::default()
    }
}

pub fn subgroup(field: &Field, volume_ordinals: &BTreeMap<usize, Vec<usize>>) -> String {
    if field.device < FIRST_VOLUME {
        return String::new();
    }
    let volumes = &volume_ordinals[&drive(field)];
    if volumes.len() == 1 {
        "Volume".into()
    } else {
        let number = volumes
            .iter()
            .position(|id| *id == field.device)
            .unwrap_or(0)
            + 1;
        format!("Volume {number}")
    }
}

pub fn section(field: &Field) -> u8 {
    if field.device >= FIRST_VOLUME {
        1
    } else if matches!(
        field.source,
        "Windows · NVMe health log" | "Windows · ATA SMART" | "smartmontools · smartctl"
    ) {
        2
    } else {
        0
    }
}

fn note(key: &str, pt: bool) -> &'static str {
    let text = match key {
        "memory_diagnostic_status" => (
            "Result of the most recent matching event still in the Windows System log. An empty log gives no information about memory health.",
            "Resultado do evento correspondente mais recente ainda no log Sistema do Windows. A ausência de registro não informa a condição da memória.",
        ),
        "memory_diagnostic_corrected" | "memory_diagnostic_uncorrected" => (
            "Sum reported by the available Linux memory controllers at capture time. Zero means these counters reported no errors.",
            "Soma informada pelos controladores de memória disponíveis no Linux no momento da captura. Zero significa que esses contadores não registraram erros.",
        ),
        "network_link_speed" | "network_rx_speed" | "network_tx_speed" => (
            "The speed negotiated by this adapter. Internet speed depends on the rest of the connection.",
            "Velocidade negociada pelo adaptador. A velocidade da internet depende do restante da conexão.",
        ),
        "network_received" | "network_sent" => (
            "Cumulative traffic from the operating system's adapter counter, including local network traffic.",
            "Tráfego acumulado pelo contador do adaptador no sistema operacional, incluindo o tráfego da rede local.",
        ),
        "uptime" => (
            "Time since the system started, measured when this inventory was captured. Shown as hours, minutes, and seconds.",
            "Tempo desde a inicialização do sistema até a captura do inventário. Exibido em horas, minutos e segundos.",
        ),
        "dedicated_vram" => (
            "Memory reserved for the graphics adapter. On dedicated cards this is typically the memory built into the card.",
            "Memória reservada para o adaptador gráfico. Em placas dedicadas, geralmente é a memória da própria placa.",
        ),
        "shared_memory" => (
            "System RAM the graphics adapter can borrow as needed. This value represents the available limit.",
            "Parte da RAM que o adaptador gráfico pode usar conforme necessário. O valor representa o limite disponível.",
        ),
        "logical_processors" => (
            "The number of CPU execution threads the operating system can schedule.",
            "Quantidade de threads de execução da CPU que o sistema operacional pode usar.",
        ),
        "physical_cores" => (
            "The number of physical processing cores reported for the CPU.",
            "Quantidade de núcleos físicos de processamento informada para a CPU.",
        ),
        "smt_cores" => (
            "Physical cores that Windows reports with more than one logical processor.",
            "Núcleos físicos para os quais o Windows informa mais de um processador lógico.",
        ),
        "core_efficiency_class" => (
            "Windows uses higher classes for cores with higher performance and lower energy efficiency.",
            "No Windows, classes mais altas indicam núcleos com maior desempenho e menor eficiência energética.",
        ),
        "l1_data_cache" | "l1_instruction_cache" | "l1_unified_cache" | "l2_cache" | "l3_cache" => {
            (
                "A small, fast memory used by the CPU. Rows labeled Total sum the distinct caches of that kind, counting a shared cache once.",
                "Memória pequena e rápida usada pela CPU. As linhas com Total somam os caches distintos desse tipo, contando cada cache compartilhado uma só vez.",
            )
        }
        "configured_speed" => (
            "The memory speed configured by the system firmware for this module.",
            "Velocidade configurada pelo firmware do sistema para este módulo de memória.",
        ),
        "interface" => (
            "The interface reported by the operating system. Some Windows storage drivers list an NVMe drive as SCSI.",
            "Interface informada pelo sistema operacional. Alguns drivers de armazenamento do Windows listam unidades NVMe como SCSI.",
        ),
        "power_on_hours" => (
            "The cumulative time the drive has recorded while powered, in hours.",
            "Total de horas que a própria unidade registrou enquanto esteve ligada.",
        ),
        "drive_health" => (
            "The latest alert reported by the drive. A drive can still have problems when it reports no alert.",
            "Último alerta informado pela unidade. Uma unidade ainda pode apresentar problemas mesmo quando não informa um alerta.",
        ),
        "ssd_endurance_used" => (
            "The manufacturer's estimate of rated SSD endurance consumed. It can exceed 100%.",
            "Estimativa do fabricante sobre a resistência do SSD já consumida. O valor pode passar de 100%.",
        ),
        "available_spare" => (
            "Percentage of the SSD's reserve for replacing physical blocks that can no longer be used.",
            "Percentual da reserva do SSD para substituir blocos físicos que já não podem ser usados.",
        ),
        "reallocated_sectors" => (
            "Sectors the drive has already replaced with spare sectors.",
            "Setores que a unidade já substituiu por setores da reserva.",
        ),
        "pending_sectors" => (
            "Sectors the drive has flagged for another check or replacement.",
            "Setores que a unidade sinalizou para nova verificação ou substituição.",
        ),
        "uncorrectable_sectors" => (
            "Sectors the drive reported it could not read or correct during an internal check.",
            "Setores que a unidade informou não conseguir ler ou corrigir durante uma verificação interna.",
        ),
        "unsafe_shutdowns" => (
            "Times the SSD recorded a loss of power without receiving its normal shutdown notification.",
            "Vezes em que o SSD registrou perda de energia sem receber a notificação normal de desligamento.",
        ),
        "battery_charge" => (
            "The charge remaining at capture time as a percentage of the battery's current full charge.",
            "Carga restante no momento da captura em relação à carga completa atual da bateria.",
        ),
        _ => return "",
    };
    if pt { text.1 } else { text.0 }
}
