use sysinfo::System;

pub struct Monitor {
    system: System,
}

impl Default for Monitor {
    fn default() -> Self {
        Self { system: System::new_all() }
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
        (self.system.used_memory() as f64 / gib,
         self.system.total_memory() as f64 / gib)
    }
}


pub fn detect_gpus() -> Vec<String> {
    use std::fs;
    let mut gpus = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") {
        for entry in entries.flatten() {
            let p = entry.path();
            let read = |name: &str| fs::read_to_string(p.join(name))
                .unwrap_or_default().trim().to_owned();
            if !read("class").starts_with("0x03") { continue; }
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
