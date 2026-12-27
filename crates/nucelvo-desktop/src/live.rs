use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use nucelvo_core::{Monitor, Sample, State};
use nucelvo_report::{sample_display, sensor_name};

use crate::{LiveMetric, graph};

pub const HEAT_ICON: i32 = 17;
pub const PERCENT_ICON: i32 = 18;

pub fn current(sample: &Sample, now: Instant, pt: bool) -> String {
    if sample.state == State::Ok
        && now.saturating_duration_since(sample.seen) > Duration::from_secs(12)
    {
        State::Stale.label(pt).into()
    } else {
        sample_display(sample, pt)
    }
}

fn current_number(sample: &Sample, now: Instant) -> Option<f64> {
    sample.value.filter(|value| {
        value.is_finite()
            && sample.state == State::Ok
            && now.saturating_duration_since(sample.seen) <= Duration::from_secs(12)
    })
}

fn is_usage(sample: &Sample) -> bool {
    sample.unit == "%"
        && (sample.id.ends_with(":load")
            || (sample.id.starts_with("cpu:logical:") && sample.id != "cpu:logical:status"))
}

pub fn usage_fraction(sample: &Sample, now: Instant) -> f32 {
    if is_usage(sample) {
        return current_number(sample, now)
            .filter(|value| (0.0..=100.0).contains(value))
            .map_or(-1.0, |value| (value / 100.0) as f32);
    }
    -1.0
}

fn hwmon_chip(sample: &Sample) -> Option<&str> {
    sample
        .id
        .strip_prefix("hwmon:")
        .and_then(|id| id.rsplit(':').nth(1))
}

#[derive(Debug, PartialEq, Eq)]
pub struct GpuDevice {
    pub key: String,
    pub label: String,
}

fn gpu_key(sample: &Sample) -> Option<&str> {
    if group_matches(3, sample) {
        return sample.id.rsplit_once(':').map(|(device, _)| device);
    }
    None
}

pub fn gpu_devices(monitor: &Monitor, now: Instant) -> Vec<GpuDevice> {
    let mut devices = BTreeMap::new();
    for sample in monitor
        .series
        .values()
        .filter_map(|series| series.points.back())
    {
        if sample.state == State::Stale
            || now.saturating_duration_since(sample.seen) > Duration::from_secs(12)
        {
            continue;
        }
        if let Some(key) = gpu_key(sample) {
            devices.entry(key).or_insert_with(|| {
                if let Some(chip) = hwmon_chip(sample) {
                    chip
                } else {
                    sample
                        .name
                        .split_once(" · ")
                        .map_or("GPU", |(_, model)| model)
                }
            });
        }
    }
    devices
        .into_iter()
        .enumerate()
        .map(|(index, (key, label))| GpuDevice {
            key: key.to_owned(),
            label: if key.starts_with("hwmon:") || label == "GPU" {
                format!("{label} #{}", index + 1)
            } else {
                label.to_owned()
            },
        })
        .collect()
}

pub fn group_matches(group: i32, sample: &Sample) -> bool {
    match group {
        1 => {
            sample.id.starts_with("cpu:")
                || sample.id.starts_with("cpufreq:")
                || matches!(
                    hwmon_chip(sample),
                    Some("coretemp" | "k10temp" | "zenpower")
                )
        }
        2 => sample.id.starts_with("memory:"),
        3 => {
            sample.id.starts_with("gpu:")
                || matches!(
                    hwmon_chip(sample),
                    Some("amdgpu" | "nouveau" | "i915" | "xe")
                )
        }
        4 => sample.unit == "°C",
        5 => sample.id.starts_with("network:"),
        6 => sample.unit == "Hz",
        7 => is_usage(sample),
        8 => sample.unit == "RPM" || sample.id.ends_with(":fan"),
        9 => sample.unit == "W",
        10 => sample.unit == "V",
        _ => true,
    }
}

pub fn tone(sample: &Sample) -> i32 {
    if group_matches(5, sample) {
        if sample.id == "network:receive" { 4 } else { 5 }
    } else if group_matches(4, sample) {
        3
    } else if group_matches(3, sample) {
        2
    } else if group_matches(2, sample) {
        1
    } else {
        0
    }
}

pub fn icon(sample: &Sample) -> i32 {
    match sample.unit {
        "°C" => HEAT_ICON,
        "RPM" => 11,
        "W" => 12,
        "MiB" => 2,
        "Hz" => 16,
        _ if sample.id == "network:receive" => 14,
        _ if sample.id == "network:send" => 15,
        _ if sample.id.ends_with(":fan") => 11,
        "%" => PERCENT_ICON,
        _ => 9,
    }
}

pub fn inline_matches(page: i32, sample: &Sample, selected_gpu: Option<&str>) -> bool {
    let chip = hwmon_chip(sample);
    if matches!(page, 0 | 4)
        && let Some(device) = gpu_key(sample)
    {
        return Some(device) == selected_gpu;
    }
    match page {
        0 => matches!(sample.id.as_str(), "cpu:load" | "memory:load") || sample.unit == "°C",
        1 => group_matches(1, sample) && sample.id != "cpu:logical:status",
        2 => sample.id == "memory:load",
        5 => matches!(chip, Some("nvme" | "drivetemp")) && sample.unit == "°C",
        6 => sample.id.starts_with("network:"),
        _ => false,
    }
}

pub fn metrics(
    monitor: &Monitor,
    page: i32,
    now: Instant,
    pt: bool,
    selected_gpu: Option<&GpuDevice>,
) -> Vec<LiveMetric> {
    let latest = |id: &str| {
        monitor
            .series
            .get(id)
            .and_then(|series| series.points.back())
    };
    let item =
        |key: &str, (en, br): (&str, &str), tone, symbol, sample: Option<&Sample>| LiveMetric {
            title: (if pt { br } else { en }).into(),
            value: sample
                .map(|reading| current(reading, now, pt))
                .unwrap_or_else(|| {
                    if key.is_empty() {
                        State::Unsupported.label(pt).into()
                    } else {
                        "—".into()
                    }
                })
                .into(),
            detail: sample
                .filter(|sample| sample.id.starts_with("gpu:") || sample.unit == "°C")
                .map(|sample| {
                    sensor_name(sample, pt)
                        .split_once(" · ")
                        .map_or(sensor_name(sample, pt), |(_, device)| device)
                })
                .unwrap_or_default()
                .into(),
            key: sample.map_or(key, |sample| sample.id.as_str()).into(),
            tone,
            glyph: sample.map_or(symbol, icon),
            available: sample
                .and_then(|reading| current_number(reading, now))
                .is_some(),
            fraction: sample.map_or(-1.0, |reading| usage_fraction(reading, now)),
            trend: sample
                .filter(|reading| reading.unit != "%" && current_number(reading, now).is_some())
                .and_then(|reading| monitor.series.get(&reading.id))
                .map(|series| graph::sparkline(series, now))
                .unwrap_or_default()
                .into(),
        };
    let cpu = || {
        item(
            "cpu:load",
            ("CPU usage", "Uso da CPU"),
            0,
            PERCENT_ICON,
            latest("cpu:load"),
        )
    };
    let ram = || {
        item(
            "memory:load",
            ("Memory usage", "Uso de memória"),
            1,
            PERCENT_ICON,
            latest("memory:load"),
        )
    };
    let gpu = |kind: &str| {
        let device = selected_gpu?;
        latest(&format!("{}:{kind}", device.key))
    };
    let gpu_load = || {
        item(
            "",
            ("GPU usage", "Uso da GPU"),
            2,
            PERCENT_ICON,
            gpu("load"),
        )
    };
    let thermal = |page| {
        monitor
            .series
            .values()
            .filter_map(|series| series.points.back())
            .find(|sample| {
                sample.unit == "°C"
                    && inline_matches(page, sample, selected_gpu.map(|device| device.key.as_str()))
                    && current_number(sample, now).is_some()
            })
    };
    let thermal_item = |sample: &Sample| {
        let name = sensor_name(sample, pt);
        let mut metric = item(&sample.id, (name, name), 3, HEAT_ICON, Some(sample));
        metric.detail = nucelvo_report::source_label(sample.source, pt).into();
        metric
    };
    match page {
        0 => {
            let temperature = if let Some(reading) =
                gpu("temperature").filter(|sample| current_number(sample, now).is_some())
            {
                item(
                    "",
                    ("GPU temperature", "Temperatura da GPU"),
                    3,
                    HEAT_ICON,
                    Some(reading),
                )
            } else {
                thermal(4)
                    .or_else(|| thermal(0))
                    .map(thermal_item)
                    .unwrap_or_else(|| {
                        item(
                            "",
                            ("Temperature", "Temperatura"),
                            3,
                            HEAT_ICON,
                            gpu("temperature"),
                        )
                    })
            };
            vec![cpu(), ram(), gpu_load(), temperature]
        }
        1 => std::iter::once(cpu())
            .chain(thermal(1).map(thermal_item))
            .collect(),
        2 => vec![ram()],
        4 if gpu("load").is_some() => vec![
            item("", ("Usage", "Uso"), 2, PERCENT_ICON, gpu("load")),
            item(
                "",
                ("Temperature", "Temperatura"),
                3,
                HEAT_ICON,
                gpu("temperature"),
            ),
            item("", ("VRAM used", "VRAM em uso"), 2, 2, gpu("vram")),
            item("", ("Fan speed", "Ventoinha"), 2, 11, gpu("fan")),
            item("", ("Power", "Potência"), 2, 12, gpu("power")),
        ],
        4 => selected_gpu
            .into_iter()
            .flat_map(|device| {
                monitor
                    .series
                    .values()
                    .filter_map(|series| series.points.back())
                    .filter(|sample| {
                        gpu_key(sample) == Some(device.key.as_str()) && sample.state != State::Stale
                    })
                    .take(5)
                    .map(|sample| {
                        let name = sensor_name(sample, pt);
                        let mut metric = item(
                            &sample.id,
                            (name, name),
                            tone(sample),
                            icon(sample),
                            Some(sample),
                        );
                        metric.detail = device.label.as_str().into();
                        metric
                    })
            })
            .collect(),
        5 => thermal(page).map(thermal_item).into_iter().collect(),
        6 => ["network:receive", "network:send"]
            .into_iter()
            .filter_map(latest)
            .map(|sample| {
                item(
                    &sample.id,
                    (&sample.name, sensor_name(sample, true)),
                    tone(sample),
                    icon(sample),
                    Some(sample),
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[test]
fn usage_tracks_keep_zero_distinct_from_missing_and_out_of_scale_readings() {
    let now = Instant::now();
    let mut sample = Sample {
        id: "gpu:nvidia:0:load".into(),
        name: "GPU usage".into(),
        name_pt: None,
        at: chrono::Utc::now(),
        seen: now,
        unit: "%",
        source: "test",
        state: State::Ok,
        value: Some(0.0),
    };
    assert_eq!(usage_fraction(&sample, now), 0.0);
    sample.value = Some(72.0);
    assert_eq!(usage_fraction(&sample, now), 0.72);
    assert_eq!(usage_fraction(&sample, now + Duration::from_secs(13)), -1.0);
    sample.value = Some(110.0);
    assert_eq!(usage_fraction(&sample, now), -1.0);
    sample.id = "gpu:nvidia:0:fan".into();
    sample.value = Some(45.0);
    assert_eq!(icon(&sample), 11);
    assert_eq!(usage_fraction(&sample, now), -1.0);
}

#[test]
fn gpu_tiles_and_inline_chart_only_use_the_selected_adapter() {
    let mut monitor = Monitor::default();
    let now = Instant::now();
    for (id, name, unit) in [
        ("gpu:nvidia:first:load", "GPU usage · Card A #1", "%"),
        (
            "gpu:nvidia:second:temperature",
            "GPU temperature · Card B #2",
            "°C",
        ),
        ("hwmon:/root/gpu-a:amdgpu:temp1", "amdgpu · edge", "°C"),
        ("hwmon:/root/gpu-b:amdgpu:temp1", "amdgpu · edge", "°C"),
    ] {
        monitor.record(Sample {
            id: id.into(),
            name: name.into(),
            name_pt: None,
            at: chrono::Utc::now(),
            seen: now,
            unit,
            source: "test",
            state: State::Ok,
            value: Some(48.0),
        });
    }
    let devices = gpu_devices(&monitor, now);
    assert_eq!(devices.len(), 4);
    assert_eq!(devices[0].label, "Card A #1");
    assert_ne!(devices[2].label, devices[3].label);
    let from_a = metrics(&monitor, 4, now, false, devices.first());
    assert_eq!(from_a[0].key, "gpu:nvidia:first:load");
    assert_eq!(from_a[1].value, State::Unsupported.label(false));
    let from_b = metrics(&monitor, 4, now, false, devices.get(1));
    assert_eq!(from_b[0].key, "gpu:nvidia:second:temperature");
    let sample = monitor.series["gpu:nvidia:second:temperature"]
        .points
        .back()
        .unwrap();
    assert!(!inline_matches(4, sample, Some(&devices[0].key)));
    assert!(inline_matches(4, sample, Some(&devices[1].key)));
    assert!(gpu_devices(&monitor, now + Duration::from_secs(13)).is_empty());
}
