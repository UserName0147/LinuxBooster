use crate::monitor::Monitor;
use crate::profiles::{Mode, Priority, Profile, Settings};
use iced::widget::{button, column, container, pick_list, progress_bar, row, text};
use iced::{clipboard, Element, Subscription, Task, Theme};
use std::time::Duration;

pub struct State {
    monitor: Monitor,
    light: bool,
    games: Vec<crate::steam::Game>,
    launch_status: String,
    profile: Option<Profile>,
    custom: Settings,
    gpus: Vec<String>,
    frequency: Option<f64>,
    temperatures: Vec<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            monitor: Monitor::default(),
            light: false,
            games: crate::steam::discover(),
            launch_status: String::new(),
            profile: None,
            custom: Settings::default(),
            gpus: crate::monitor::detect_gpus(),
            frequency: crate::monitor::cpu_frequency(),
            temperatures: crate::monitor::temperatures(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    ToggleTheme,
    RefreshGames,
    LaunchGame(u32),
    LaunchFinished(u32, Result<(), String>),
    SelectProfile(Profile),
    SelectMode(Mode),
    SelectPriority(Priority),
    CopyOptions,
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Tick => {
            state.monitor.refresh();
            state.frequency = crate::monitor::cpu_frequency();
            state.temperatures = crate::monitor::temperatures();
        }
        Message::RefreshGames => state.games = crate::steam::discover(),
        Message::LaunchGame(id) => {
            state.launch_status = format!("Передаём запрос Steam ({id})…");
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(crate::steam::launch(id));
            });
            return Task::perform(receiver, move |result| {
                Message::LaunchFinished(id, result.unwrap_or_else(|err| Err(err.to_string())))
            });
        }
        Message::LaunchFinished(id, result) => {
            state.launch_status = match result {
                Ok(()) => format!("Запрос запуска передан Steam ({id})"),
                Err(err) => format!("Ошибка запуска Steam ({id}): {err}"),
            };
        }
        Message::SelectProfile(profile) => state.profile = Some(profile),
        Message::SelectMode(mode) => state.custom.mode = mode,
        Message::SelectPriority(priority) => state.custom.priority = priority,
        Message::CopyOptions => {
            if let Some(profile) = state.profile {
                return clipboard::write(profile.settings(state.custom).steam_options());
            }
        }
        Message::ToggleTheme => state.light = !state.light,
    }
    Task::none()
}

pub fn subscription(_: &State) -> Subscription<Message> {
    iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick)
}

pub fn theme(state: &State) -> Theme {
    if state.light {
        Theme::Light
    } else {
        Theme::Dark
    }
}

fn profiles(state: &State) -> Element<'_, Message> {
    let mut panel = column![
        text("Профиль запуска Steam").size(24),
        pick_list(Profile::ALL, state.profile, Message::SelectProfile)
            .placeholder("Выбрать профиль"),
    ]
    .spacing(10);

    if state.profile == Some(Profile::Custom) {
        panel = panel
            .push(pick_list(
                Mode::ALL,
                Some(state.custom.mode),
                Message::SelectMode,
            ))
            .push(pick_list(
                Priority::ALL,
                Some(state.custom.priority),
                Message::SelectPriority,
            ));
    }

    if let Some(profile) = state.profile {
        let settings = profile.settings(state.custom);
        if profile != Profile::Custom {
            panel = panel.push(text(format!("Режим: {}", settings.mode)));
        }
        if settings.mode.needs_power_profiles() {
            panel = panel.push(text(
                "Для этого режима Steam должен иметь доступ к powerprofilesctl.",
            ));
        }
        if settings.mode == Mode::GameMode {
            panel = panel.push(text(
                "Требуется GameMode с gamemoderun, доступным внутри Steam.",
            ));
        }
        panel = panel
            .push(text(settings.steam_options()))
            .push(button("Скопировать параметры запуска").on_press(Message::CopyOptions))
            .push(text("В Steam откройте свойства нужной игры и вставьте команду в «Параметры запуска». Сохраните прежние параметры, если они есть. Steam будет использовать этот профиль при каждом запуске игры, пока команда указана."));
    }

    panel.into()
}

pub fn view(state: &State) -> Element<'_, Message> {
    let cpu = state.monitor.cpu().clamp(0.0, 100.0);
    let (used, total) = state.monitor.ram();
    let ram = if total > 0.0 {
        (100.0 * used / total) as f32
    } else {
        0.0
    };
    let mut games = column![row![
        text("Игры Steam").size(24),
        button("Обновить").on_press(Message::RefreshGames)
    ]
    .spacing(16)];
    if state.games.is_empty() {
        games = games.push(text("Игры Steam не найдены"));
    }
    for game in &state.games {
        games = games.push(
            row![
                text(format!("{} (AppID: {})", game.name, game.id)),
                button("Запустить").on_press(Message::LaunchGame(game.id))
            ]
            .spacing(12),
        );
    }
    games = games.push(text(state.launch_status.as_str()));
    container(iced::widget::scrollable(
        column![
            row![
                text("LinuxBooster").size(32),
                button("Сменить тему").on_press(Message::ToggleTheme)
            ]
            .spacing(24),
            text("Мониторинг системы").size(24),
            text(format!("CPU: {:.1}%", cpu)),
            progress_bar(0.0..=100.0, cpu),
            text(format!("RAM: {:.2} / {:.2} ГиБ", used, total)),
            progress_bar(0.0..=100.0, ram.clamp(0.0, 100.0)),
            text(
                state
                    .frequency
                    .map(|f| format!("CPU: {:.2} ГГц", f / 1000.0))
                    .unwrap_or_else(|| "Частота CPU недоступна".into())
            ),
            text(if state.temperatures.is_empty() {
                "Температуры недоступны".into()
            } else {
                state.temperatures.join("\n")
            }),
            text("Видеокарты").size(20),
            text(if state.gpus.is_empty() {
                "Не обнаружены".to_owned()
            } else {
                state.gpus.join("\n")
            }),
            profiles(state),
            games.spacing(10),
        ]
        .spacing(16),
    ))
    .padding(24)
    .into()
}
