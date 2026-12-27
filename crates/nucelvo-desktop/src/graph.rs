use nucelvo_core::{Sample, Series};
use nucelvo_report::sensor_value;
use std::{
    fmt::Write,
    time::{Duration, Instant},
};

pub struct Plot {
    pub path: String,
    pub comparison: String,
    pub area: String,
    pub low: String,
    pub high: String,
}

pub fn plot(
    series: &Series,
    comparison: Option<&Series>,
    now: Instant,
    range: Duration,
    pt: bool,
) -> Plot {
    let mut result = Plot {
        path: String::new(),
        comparison: String::new(),
        area: String::new(),
        low: String::new(),
        high: String::new(),
    };
    let Some(last) = series.points.back() else {
        return result;
    };
    let primary = recent_points(series, now, range);
    let comparison = comparison
        .filter(|other| {
            other
                .points
                .back()
                .is_some_and(|sample| sample.unit == last.unit)
        })
        .map(|other| recent_points(other, now, range))
        .unwrap_or_default();
    let span = primary
        .iter()
        .chain(&comparison)
        .filter_map(|sample| sample.value)
        .fold(None, |span: Option<(f64, f64)>, value| {
            Some(span.map_or((value, value), |(min, max)| {
                (min.min(value), max.max(value))
            }))
        });
    let Some((minimum, maximum)) = span else {
        return result;
    };
    let (low, high) = if last.unit == "%" {
        (0.0, maximum.max(100.0))
    } else if last.unit == "bit/s" {
        (0.0, (maximum * 1.12).max(1.0))
    } else {
        let min_pad = if last.unit == "Hz" { 1e6 } else { 0.1 };
        let pad = ((maximum - minimum) * 0.12).max(min_pad);
        (minimum - pad, maximum + pad)
    };
    result.low = sensor_value(low, last.unit, pt);
    result.high = sensor_value(high, last.unit, pt);
    (result.path, result.area) = curve(&primary, now, range, low, high);
    (result.comparison, _) = curve(&comparison, now, range, low, high);
    result
}

pub fn sparkline(series: &Series, now: Instant) -> String {
    let range = Duration::from_secs(60);
    let recent = recent_points(series, now, range);
    let mut values = recent.iter().filter_map(|sample| sample.value);
    let Some(first) = values.next() else {
        return String::new();
    };
    let Some(second) = values.next() else {
        return String::new();
    };
    let (low, high) = values.fold(
        (first.min(second), first.max(second)),
        |(low, high), value| (low.min(value), high.max(value)),
    );
    let pad = ((high - low) * 0.12).max(0.1);
    curve(&recent, now, range, low - pad, high + pad).0
}

fn recent_points(series: &Series, now: Instant, range: Duration) -> Vec<&Sample> {
    series
        .points
        .iter()
        .filter(|point| now.saturating_duration_since(point.seen) <= range)
        .collect()
}

fn curve(
    recent: &[&Sample],
    now: Instant,
    range: Duration,
    low: f64,
    high: f64,
) -> (String, String) {
    let mut path = String::new();
    let mut area = String::new();
    let Some(last) = recent.last() else {
        return (path, area);
    };
    let cadence = if last.id.starts_with("cpu:")
        || last.id.starts_with("memory:")
        || last.id.starts_with("network:")
    {
        1
    } else {
        5
    };
    let gap = Duration::from_millis(cadence * 1800);
    let stride = recent.len().div_ceil(250).max(1);
    let mut previous: Option<Instant> = None;
    let mut draw_line = false;
    let mut edge = None;
    for (index, sample) in recent.iter().enumerate() {
        let Some(value) = sample.value else {
            close_area(&mut area, edge.take());
            previous = None;
            draw_line = false;
            continue;
        };
        if previous.is_some_and(|seen| sample.seen.saturating_duration_since(seen) > gap) {
            close_area(&mut area, edge.take());
            draw_line = false;
        }
        previous = Some(sample.seen);
        if draw_line && index % stride != 0 && index + 1 < recent.len() {
            continue;
        }
        let age = now.saturating_duration_since(sample.seen).as_secs_f64();
        let x = 998.0 - 996.0 * age / range.as_secs_f64();
        let y = (98.0 - 96.0 * (value - low) / (high - low)).clamp(2.0, 98.0);
        if draw_line {
            let _ = write!(path, " L{x:.1},{y:.1}");
            let _ = write!(area, " L{x:.1},{y:.1}");
        } else {
            let _ = write!(path, " M{x:.1},{y:.1} h0.3");
            let _ = write!(area, " M{x:.1},100 L{x:.1},{y:.1}");
        }
        edge = Some(x);
        draw_line = true;
    }
    close_area(&mut area, edge);
    (path, area)
}

fn close_area(area: &mut String, edge: Option<f64>) {
    if let Some(edge) = edge {
        let _ = write!(area, " L{edge:.1},100 Z");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucelvo_core::{Monitor, Sample, State};

    #[test]
    fn graph_breaks_lines_at_missing_values_and_delayed_samples() {
        let start = Instant::now();
        let mut monitor = Monitor::default();
        for (second, value) in [
            (0, Some(0.0)),
            (1, None),
            (2, Some(100.0)),
            (7, Some(50.0)),
            (8, Some(25.0)),
        ] {
            monitor.record(Sample {
                id: "cpu:load".into(),
                name: "CPU".into(),
                name_pt: None,
                unit: "%",
                source: "test",
                seen: start + Duration::from_secs(second),
                at: chrono::Utc::now(),
                state: if value.is_some() {
                    State::Ok
                } else {
                    State::TemporarilyUnavailable
                },
                value,
            });
        }
        let plot = plot(
            &monitor.series["cpu:load"],
            None,
            start + Duration::from_secs(8),
            Duration::from_secs(60),
            false,
        );
        assert_eq!(plot.path.matches('M').count(), 3);
        assert_eq!(plot.path.matches('L').count(), 1);
        assert_eq!(plot.area.matches('Z').count(), 3);
        assert_eq!((plot.low.as_str(), plot.high.as_str()), ("0.0%", "100.0%"));
    }

    #[test]
    fn comparison_uses_a_shared_scale_and_rejects_different_units() {
        let now = Instant::now();
        let range = Duration::from_secs(60);
        let mut monitor = Monitor::default();
        for (id, unit, value) in [
            ("temp:a", "°C", 30.0),
            ("temp:b", "°C", 70.0),
            ("fan", "RPM", 1800.0),
        ] {
            monitor.record(Sample {
                id: id.into(),
                seen: now,
                at: chrono::Utc::now(),
                name: id.into(),
                name_pt: None,
                unit,
                source: "test",
                state: State::Ok,
                value: Some(value),
            });
        }
        let primary = &monitor.series["temp:a"];
        let pair = plot(primary, Some(&monitor.series["temp:b"]), now, range, false);
        assert_eq!(pair.low, sensor_value(25.2, "°C", false));
        assert_eq!(pair.high, sensor_value(74.8, "°C", false));
        assert_ne!(pair.path, pair.comparison);
        assert!(!pair.comparison.is_empty());

        let incompatible = plot(primary, Some(&monitor.series["fan"]), now, range, false);
        let single = plot(primary, None, now, range, false);
        assert_eq!(incompatible.path, single.path);
        assert_eq!(incompatible.high, single.high);
        assert!(incompatible.comparison.is_empty());
    }
}
