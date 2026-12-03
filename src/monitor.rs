use sysinfo::System;

pub struct Monitor {
    system: System,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            system: System::new_all(),
        }
    }
}

impl Monitor {
    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
    }

    pub fn cpu(&self) -> f32 {
        self.system.global_cpu_usage()
    }

    pub fn ram(&self) -> (f64, f64) {
        let gib = 1_073_741_824.0;
        (
            self.system.used_memory() as f64 / gib,
            self.system.total_memory() as f64 / gib,
        )
    }
}

pub fn detect_gpus() -> Vec<String> {
    use std::fs;
    let mut gpus = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") {
        for entry in entries.flatten() {
            let p = entry.path();
            let read = |name: &str| {
                fs::read_to_string(p.join(name))
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            };
            if !read("class").starts_with("0x03") {
                continue;
            }
            let vendor = read("vendor");
            let name = match vendor.as_str() {
                "0x8086" => "Intel",
                "0x10de" => "NVIDIA",
                "0x1002" => "AMD",
                _ => "Unknown",
            };
            gpus.push(format!("{} ({}:{})", name, vendor, read("device")));
        }
    }
    gpus.sort();
    gpus
}

pub fn cpu_frequency() -> Option<f64> {
    let data = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    let values: Vec<f64> = data
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.trim() == "cpu MHz" {
                value.trim().parse().ok()
            } else {
                None
            }
        })
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

pub struct Temperature {
    pub sensor: String,
    pub celsius: f64,
}

pub fn temperatures() -> Vec<Temperature> {
    use std::fs;
    let mut readings = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = fs::read_to_string(p.join("name")).unwrap_or_default();
            if let Ok(files) = fs::read_dir(&p) {
                for file in files.flatten() {
                    let filename = file.file_name().to_string_lossy().into_owned();
                    if !filename.starts_with("temp") || !filename.ends_with("_input") {
                        continue;
                    }
                    if let Some(value) = fs::read_to_string(file.path())
                        .ok()
                        .and_then(|s| s.trim().parse::<f64>().ok())
                    {
                        let label =
                            fs::read_to_string(p.join(filename.replace("_input", "_label")))
                                .unwrap_or(filename);
                        readings.push(Temperature {
                            sensor: format!("{} / {}", name.trim(), label.trim()),
                            celsius: value / 1000.0,
                        });
                    }
                }
            }
        }
    }
    readings.sort_by(|left, right| left.sensor.cmp(&right.sensor));
    readings
}
