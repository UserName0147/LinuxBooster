use crate::monitor::Monitor;
use iced::{Element, Subscription, Theme};
use iced::widget::{button, column, container, progress_bar, row, text};
use std::time::Duration;

pub struct State {
    monitor: Monitor,
    light: bool,
    gpus: Vec<String>,
}

impl Default for State {
    fn default() -> Self {
        Self { monitor: Monitor::default(), light: false, gpus: crate::monitor::detect_gpus() }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    ToggleTheme,
}

pub fn update(state: &mut State, message: Message) {
    match message {
        Message::Tick => state.monitor.refresh(),
        Message::ToggleTheme => state.light = !state.light,
    }
}

pub fn subscription(_: &State) -> Subscription<Message> {
    iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick)
}

pub fn theme(state: &State) -> Theme {
    if state.light { Theme::Light } else { Theme::Dark }
}

pub fn view(state: &State) -> Element<'_, Message> {
    let cpu = state.monitor.cpu().clamp(0.0, 100.0);
    let (used, total) = state.monitor.ram();
    let ram = if total > 0.0 { (100.0 * used / total) as f32 } else { 0.0 };
    container(column![
        row![text("LinuxBooster").size(32),
            button("Сменить тему").on_press(Message::ToggleTheme)].spacing(24),
        text("Мониторинг системы").size(24),
        text(format!("CPU: {:.1}%", cpu)),
        progress_bar(0.0..=100.0, cpu),
        text(format!("RAM: {:.2} / {:.2} ГиБ", used, total)),
        progress_bar(0.0..=100.0, ram.clamp(0.0, 100.0)),
        text("Видеокарты").size(20),
        text(if state.gpus.is_empty() { "Не обнаружены".to_owned() } else { state.gpus.join("\n") }),
        text("Прототип 0.1.0 — оптимизация пока недоступна.")
    ].spacing(16)).padding(24).into()
}
