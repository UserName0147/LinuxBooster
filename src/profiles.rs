use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    PowerSaver,
    Balanced,
    Performance,
    Custom,
}

impl Profile {
    pub const ALL: [Self; 4] = [
        Self::PowerSaver,
        Self::Balanced,
        Self::Performance,
        Self::Custom,
    ];

    pub fn settings(self, custom: Settings) -> Settings {
        let mode = match self {
            Self::PowerSaver => Mode::PowerSaver,
            Self::Balanced => Mode::System,
            Self::Performance => Mode::GameMode,
            Self::Custom => return custom,
        };
        Settings {
            mode,
            ..Settings::default()
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PowerSaver => "Энергосбережение",
            Self::Balanced => "Сбалансированный",
            Self::Performance => "Производительность",
            Self::Custom => "Пользовательский",
        })
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    System,
    PowerSaver,
    Performance,
    GameMode,
}

impl Mode {
    pub const ALL: [Self; 4] = [
        Self::System,
        Self::PowerSaver,
        Self::Performance,
        Self::GameMode,
    ];

    pub fn needs_power_profiles(self) -> bool {
        matches!(self, Self::PowerSaver | Self::Performance)
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::System => "Текущий системный режим",
            Self::PowerSaver => "Энергосбережение системы",
            Self::Performance => "Производительность системы",
            Self::GameMode => "Feral GameMode",
        })
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    #[default]
    Normal,
    Low,
    Lowest,
}

impl Priority {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Low, Self::Lowest];
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Normal => "Обычный приоритет CPU",
            Self::Low => "Пониженный приоритет CPU (+5)",
            Self::Lowest => "Низкий приоритет CPU (+10)",
        })
    }
}

#[derive(Default, Clone, Copy)]
pub struct Settings {
    pub mode: Mode,
    pub priority: Priority,
}

impl Settings {
    pub fn steam_options(self) -> String {
        let mode = match self.mode {
            Mode::System => "",
            Mode::PowerSaver => "powerprofilesctl launch --profile power-saver --appid io.github.UserName0147.LinuxBooster --reason LinuxBooster -- ",
            Mode::Performance => "powerprofilesctl launch --profile performance --appid io.github.UserName0147.LinuxBooster --reason LinuxBooster -- ",
            Mode::GameMode => "gamemoderun ",
        };
        let priority = match self.priority {
            Priority::Normal => "",
            Priority::Low => "nice -n 5 ",
            Priority::Lowest => "nice -n 10 ",
        };
        // Keep nice outside gamemoderun so its preload applies to the game, not to nice.
        format!("{priority}{mode}%command%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_build_expected_steam_options() {
        let custom = Settings {
            mode: Mode::GameMode,
            priority: Priority::Low,
        };
        assert_eq!(
            Profile::Balanced.settings(custom).steam_options(),
            "%command%"
        );
        assert_eq!(
            Profile::Performance.settings(custom).steam_options(),
            "gamemoderun %command%"
        );
        let powersave = Profile::PowerSaver.settings(custom).steam_options();
        assert!(powersave.starts_with("powerprofilesctl launch --profile power-saver "));
        assert!(powersave.ends_with(" -- %command%"));
        assert_eq!(
            Profile::Custom.settings(custom).steam_options(),
            "nice -n 5 gamemoderun %command%"
        );
    }
}
