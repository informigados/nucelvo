use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Instant,
};

use chrono::Local;
use nucelvo_core::Sample;
use nucelvo_report::SensorCsv;

pub struct Recording {
    samples: Option<mpsc::SyncSender<Vec<Sample>>>,
    ready: mpsc::Receiver<(Instant, PathBuf)>,
    worker: JoinHandle<io::Result<Option<PathBuf>>>,
    pub started: Option<Instant>,
    pub overflowed: bool,
}

impl Recording {
    pub fn choose(pt: bool) -> io::Result<Self> {
        Self::start(move || {
            let title = if pt {
                "Salvar gravação de sensores do Nucelvo"
            } else {
                "Save Nucelvo Sensor Recording"
            };
            rfd::FileDialog::new()
                .set_title(title)
                .set_file_name(format!(
                    "nucelvo-sensors-{}.csv",
                    Local::now().format("%Y%m%d-%H%M%S")
                ))
                .add_filter("CSV", &["csv"])
                .save_file()
        })
    }

    fn start(choose: impl FnOnce() -> Option<PathBuf> + Send + 'static) -> io::Result<Self> {
        let (samples, batches) = mpsc::sync_channel::<Vec<Sample>>(16);
        let (opened, ready) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("sensor-recording".into())
            .spawn(move || {
                let Some(path) = choose().map(csv_path) else {
                    return Ok(None);
                };
                let mut csv = open(&path)?;
                if opened.send((Instant::now(), path.clone())).is_ok() {
                    for batch in batches {
                        csv.write_batch(&batch)?;
                    }
                }
                Ok(Some(path))
            })?;
        Ok(Self {
            samples: Some(samples),
            ready,
            worker,
            started: None,
            overflowed: false,
        })
    }

    pub fn poll_started(&mut self) -> Option<PathBuf> {
        let (started, path) = self.ready.try_recv().ok()?;
        self.started = Some(started);
        Some(path)
    }

    pub fn submit(&mut self, samples: Vec<Sample>) {
        if !samples.is_empty()
            && let Some(sender) = &self.samples
            && let Err(error) = sender.try_send(samples)
        {
            self.overflowed = matches!(error, mpsc::TrySendError::Full(_));
            self.stop();
        }
    }

    pub fn stop(&mut self) {
        self.samples.take();
    }

    pub fn accepting(&self) -> bool {
        self.started.is_some() && self.samples.is_some()
    }

    pub fn is_finished(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn finish(mut self) -> io::Result<Option<PathBuf>> {
        self.stop();
        self.worker
            .join()
            .map_err(|_| io::Error::other("sensor recording worker failed"))?
    }
}

fn csv_path(mut path: PathBuf) -> PathBuf {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        && let Some(mut name) = path.file_name().map(|name| name.to_os_string())
    {
        name.push(".csv");
        path.set_file_name(name);
    }
    path
}

fn open(path: &Path) -> io::Result<SensorCsv<File>> {
    SensorCsv::new(File::create_new(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    use chrono::Utc;
    use nucelvo_core::State;

    #[test]
    fn streams_batches_and_drains_on_stop_without_leaking_internal_ids() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("readings");
        let mut recording = Recording::start(move || Some(target)).unwrap();
        let (seen, path) = recording
            .ready
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        assert_eq!(path.file_name().unwrap(), "readings.csv");
        let mut sample = Sample {
            id: "internal-device-identifier".into(),
            name: "=temperature".into(),
            name_pt: None,
            at: Utc::now(),
            seen,
            unit: "°C",
            source: "test",
            state: State::Ok,
            value: Some(0.0),
        };
        recording.submit(vec![sample.clone()]);
        sample.state = State::Stale;
        recording.submit(vec![sample]);
        assert_eq!(recording.finish().unwrap(), Some(path.clone()));
        let csv = std::fs::read_to_string(path).unwrap();
        let rows = csv.lines().collect::<Vec<_>>();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], "sampled_at,sensor,name,value,unit,state,source");
        assert!(rows[1].ends_with(",0,'=temperature,0,°C,ok,test"));
        assert!(rows[2].ends_with(",0,'=temperature,,°C,stale,test"));
        assert!(!csv.contains("internal-device-identifier"));
    }

    #[test]
    fn cancel_and_existing_destination_leave_user_files_intact() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("existing.csv");
        std::fs::write(&path, "keep this").unwrap();
        let target = path.clone();
        let recording = Recording::start(move || Some(target)).unwrap();
        assert_eq!(
            recording.finish().unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read_to_string(path).unwrap(), "keep this");
        assert!(
            Recording::start(|| None)
                .unwrap()
                .finish()
                .unwrap()
                .is_none()
        );
    }
}
