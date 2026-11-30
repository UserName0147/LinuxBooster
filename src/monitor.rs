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
