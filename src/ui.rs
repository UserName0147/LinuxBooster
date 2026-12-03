mod style;

use crate::monitor::{Monitor, Temperature};
use crate::profiles::{Mode, Priority, Profile, Settings};
use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{clipboard, Element, Subscription, Task, Theme};
use iced::{Alignment, Color, Font, Length, Padding};
use std::{collections::VecDeque, time::Duration};
use style::{rounded_border, Colors, HEADING};

const HISTORY_SAMPLES: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Overview,
    Games,
    Profiles,
    Benchmark,
}

impl Page {
    const ALL: [Self; 4] = [Self::Overview, Self::Games, Self::Profiles, Self::Benchmark];

    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Мониторинг",
            Self::Games => "Игры Steam",
            Self::Profiles => "Профили",
            Self::Benchmark => "Benchmark",
        }
    }
}

enum LaunchStatus {
    Pending,
    Sent,
    Failed(String),
}

fn remember(history: &mut VecDeque<f32>, sample: f32) {
    if history.len() == HISTORY_SAMPLES {
        history.pop_front();
    }
    history.push_back(sample.clamp(0.0, 100.0));
}

pub struct State {
    monitor: Monitor,
    baseline: String,
    optimized: String,
    benchmark_result: String,
    light: bool,
    games: Vec<crate::steam::Game>,
    page: Page,
    query: String,
    launch: Option<(u32, LaunchStatus)>,
    copied: bool,
    cpu_history: VecDeque<f32>,
    ram_history: VecDeque<f32>,
    profile: Option<Profile>,
    custom: Settings,
    gpus: Vec<String>,
    frequency: Option<f64>,
    temperatures: Vec<Temperature>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            monitor: Monitor::default(),
            baseline: String::new(),
            optimized: String::new(),
            benchmark_result: String::new(),
            light: false,
            games: crate::steam::discover(),
            page: Page::default(),
            query: String::new(),
            launch: None,
            copied: false,
            cpu_history: VecDeque::with_capacity(HISTORY_SAMPLES),
            ram_history: VecDeque::with_capacity(HISTORY_SAMPLES),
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
    Navigate(Page),
    Search(String),
    RefreshGames,
    LaunchGame(u32),
    LaunchFinished(u32, Result<(), String>),
    SelectProfile(Profile),
    SelectMode(Mode),
    SelectPriority(Priority),
    CopyOptions,
    Baseline(String),
    Optimized(String),
    CompareBenchmark,
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Tick => {
            state.monitor.refresh();
            remember(&mut state.cpu_history, state.monitor.cpu());
            remember(&mut state.ram_history, ram_percentage(state.monitor.ram()));
            state.frequency = crate::monitor::cpu_frequency();
            state.temperatures = crate::monitor::temperatures();
        }
        Message::Navigate(page) => {
            state.page = page;
            return scrollable::snap_to(page_scroll(), scrollable::RelativeOffset::START);
        }
        Message::Search(query) => state.query = query,
        Message::RefreshGames => state.games = crate::steam::discover(),
        Message::LaunchGame(id) => {
            state.launch = Some((id, LaunchStatus::Pending));
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(crate::steam::launch(id));
            });
            return Task::perform(receiver, move |result| {
                Message::LaunchFinished(id, result.unwrap_or_else(|err| Err(err.to_string())))
            });
        }
        Message::LaunchFinished(id, result) => {
            if let Some((active_id, status)) = &mut state.launch {
                if *active_id == id {
                    *status = match result {
                        Ok(()) => LaunchStatus::Sent,
                        Err(err) => LaunchStatus::Failed(err),
                    };
                }
            }
        }
        Message::SelectProfile(profile) => {
            state.profile = Some(profile);
            state.copied = false;
        }
        Message::SelectMode(mode) => {
            state.custom.mode = mode;
            state.copied = false;
        }
        Message::SelectPriority(priority) => {
            state.custom.priority = priority;
            state.copied = false;
        }
        Message::CopyOptions => {
            if let Some(profile) = state.profile {
                state.copied = true;
                return clipboard::write(profile.settings(state.custom).steam_options());
            }
        }
        Message::Baseline(value) => { state.baseline = value; state.benchmark_result.clear(); }
        Message::Optimized(value) => { state.optimized = value; state.benchmark_result.clear(); }
        Message::CompareBenchmark => {
            state.benchmark_result = match (crate::benchmark::read(&state.baseline), crate::benchmark::read(&state.optimized)) {
                (Ok(a), Ok(b)) => format!("Средний FPS по замерам: {:.1} → {:.1} ({:+.1}%)\nСреднее нижнего 1% замеров FPS: {:.1} → {:.1}\nКоличество замеров: {} / {}", a.average, b.average, (b.average/a.average-1.0)*100.0, a.low, b.low, a.samples, b.samples),
                (Err(e), _) => format!("Без оптимизации: {e}"),
                (_, Err(e)) => format!("С оптимизацией: {e}"),
            };
        }
        Message::ToggleTheme => state.light = !state.light,
    }
    Task::none()
}

pub fn subscription(_: &State) -> Subscription<Message> {
    iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick)
}

pub fn theme(state: &State) -> Theme {
    Colors::new(state.light).theme()
}

fn ram_percentage((used, total): (f64, f64)) -> f32 {
    if total > 0.0 {
        (100.0 * used / total).clamp(0.0, 100.0) as f32
    } else {
        0.0
    }
}

fn sidebar(state: &State, colors: Colors) -> Element<'_, Message> {
    let brand_mark = container(text("LB").font(HEADING).size(13))
        .center_x(32)
        .center_y(32)
        .style(move |_| {
            container::Style::default()
                .color(colors.on_accent)
                .background(colors.accent)
                .border(iced::border::rounded(9))
        });
    let brand = row![brand_mark, text("LinuxBooster").font(HEADING).size(18)]
        .spacing(9)
        .align_y(Alignment::Center);
    let mut nav = column![].spacing(5);
    for page in Page::ALL {
        let active = state.page == page;
        nav = nav.push(
            button(text(page.title()).font(HEADING).size(15))
                .width(Length::Fill)
                .padding([11, 12])
                .on_press(Message::Navigate(page))
                .style(move |_, status| {
                    let highlighted = active
                        || matches!(status, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        text_color: if active { colors.accent } else { colors.muted },
                        background: highlighted.then_some(colors.raised.into()),
                        border: iced::border::rounded(8),
                        ..button::Style::default()
                    }
                }),
        );
    }
    let theme_label = if state.light {
        "Тёмная тема"
    } else {
        "Светлая тема"
    };
    let theme_switch = colors
        .action(theme_label, Message::ToggleTheme, false)
        .width(Length::Fill);

    container(column![
        brand,
        Space::with_height(31),
        nav,
        Space::with_height(Length::Fill),
        theme_switch
    ])
    .width(194)
    .height(Length::Fill)
    .padding([24, 16])
    .style(move |_| container::Style::default().background(colors.sidebar))
    .into()
}

fn heading(title: &str) -> iced::widget::Text<'_> {
    text(title).font(HEADING).size(34)
}

fn series(samples: &VecDeque<f32>, tint: Color, track: Color) -> Element<'_, Message> {
    let mut chart = row![].spacing(4).align_y(Alignment::End);
    for _ in samples.len()..HISTORY_SAMPLES {
        chart = chart.push(Space::new(Length::Fill, 44));
    }
    for &sample in samples {
        let height = 3.0 + sample * 0.41;
        chart = chart.push(container(Space::new(Length::Fill, height)).style(move |_| {
            container::Style::default()
                .background(tint)
                .border(iced::border::rounded(3))
        }));
    }
    container(chart)
        .width(Length::Fill)
        .align_bottom(44)
        .padding(Padding::ZERO.bottom(4))
        .style(move |_| container::Style::default().border(rounded_border(track, 5)))
        .into()
}

fn metric<'a>(
    colors: Colors,
    title: &'a str,
    value: String,
    detail: String,
    samples: &'a VecDeque<f32>,
    accent: Color,
) -> Element<'a, Message> {
    colors
        .panel(
            column![
                colors.muted(title),
                text(value).font(HEADING).size(38).color(accent),
                colors.muted(detail),
                Space::with_height(3),
                series(samples, accent, colors.raised),
            ]
            .spacing(8),
        )
        .width(Length::FillPortion(1))
        .padding(18)
        .into()
}

fn overview(state: &State, colors: Colors) -> Element<'_, Message> {
    let cpu = state.monitor.cpu().clamp(0.0, 100.0);
    let ram = state.monitor.ram();
    let frequency = state
        .frequency
        .map(|f| format!("Средняя частота · {:.2} ГГц", f / 1000.0))
        .unwrap_or_else(|| "Частота недоступна".into());
    let header = row![
        heading("Мониторинг"),
        Space::with_width(Length::Fill),
        colors.muted("История за 24 с"),
    ]
    .spacing(12)
    .align_y(Alignment::Center);
    let metrics = row![
        metric(
            colors,
            "ПРОЦЕССОР",
            format!("{cpu:.0}%"),
            frequency,
            &state.cpu_history,
            colors.accent
        ),
        metric(
            colors,
            "ОПЕРАТИВНАЯ ПАМЯТЬ",
            format!("{:.0}%", ram_percentage(ram)),
            format!("{:.2} из {:.2} ГиБ", ram.0, ram.1),
            &state.ram_history,
            colors.secondary
        ),
    ]
    .spacing(14);
    let mut sensors = column![text("Температура").font(HEADING).size(18)].spacing(12);
    if state.temperatures.is_empty() {
        sensors = sensors.push(colors.muted("Датчики температуры недоступны"));
    }
    for reading in &state.temperatures {
        sensors = sensors.push(
            row![
                colors.muted(reading.sensor.as_str()).width(Length::Fill),
                text(format!("{:.1} °C", reading.celsius))
                    .font(HEADING)
                    .size(14),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    let mut graphics = column![text("Видеокарты").font(HEADING).size(18)].spacing(12);
    if state.gpus.is_empty() {
        graphics = graphics.push(colors.muted("Видеокарты не обнаружены"));
    }
    for gpu in &state.gpus {
        graphics = graphics.push(colors.muted(gpu.as_str()));
    }
    let hardware = row![
        colors
            .panel(sensors)
            .width(Length::FillPortion(3))
            .padding(18),
        colors
            .panel(graphics)
            .width(Length::FillPortion(2))
            .padding(18),
    ]
    .spacing(14);
    column![header, metrics, hardware].spacing(20).into()
}

fn games(state: &State, colors: Colors) -> Element<'_, Message> {
    let query = state.query.trim().to_lowercase();
    let matches: Vec<_> = state
        .games
        .iter()
        .filter(|game| {
            query.is_empty()
                || game.name.to_lowercase().contains(&query)
                || game.id.to_string().contains(&query)
        })
        .collect();

    let mut page = column![
        row![
            heading("Игры Steam").width(Length::Fill),
            colors.action("Обновить список", Message::RefreshGames, false),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        row![
            text_input("Поиск по названию или AppID", &state.query)
                .on_input(Message::Search)
                .style(move |_, status| colors.search_style(status))
                .size(15)
                .padding([10, 12])
                .width(Length::Fill),
            colors.muted(format!("Найдено: {}", matches.len())),
        ]
        .spacing(14)
        .align_y(Alignment::Center),
    ]
    .spacing(16);

    if let Some((id, status)) = &state.launch {
        let name = state
            .games
            .iter()
            .find(|game| game.id == *id)
            .map(|game| game.name.clone())
            .unwrap_or_else(|| format!("AppID {id}"));
        let (message, tint) = match status {
            LaunchStatus::Pending => (format!("Передаём запрос в Steam · {name}"), colors.muted),
            LaunchStatus::Sent => (format!("Запрос передан в Steam · {name}"), colors.accent),
            LaunchStatus::Failed(err) => {
                (format!("Ошибка запуска · {name} ({err})"), colors.danger)
            }
        };
        page = page.push(
            colors
                .panel(text(message).size(14).color(tint))
                .width(Length::Fill)
                .padding([12, 14]),
        );
    }

    let mut list = column![].spacing(8);
    if matches.is_empty() {
        let hint = if state.games.is_empty() {
            "В локальных библиотеках Steam игры не найдены."
        } else {
            "По этому запросу игры не найдены."
        };
        list = list.push(
            colors
                .panel(colors.muted(hint))
                .width(Length::Fill)
                .padding(18),
        );
    }
    for game in matches {
        let details = column![
            text(game.name.as_str()).font(HEADING).size(16),
            colors.muted(format!("AppID {}", game.id)).size(12),
        ]
        .width(Length::Fill)
        .spacing(3);
        let launch = colors.action("Запустить", Message::LaunchGame(game.id), false);
        let row = row![details, launch].spacing(16).align_y(Alignment::Center);
        list = list.push(colors.panel(row).width(Length::Fill).padding([11, 14]));
    }

    page.push(list).into()
}

fn profile_card(profile: Profile, selected: bool, colors: Colors) -> Element<'static, Message> {
    let (description, accent) = match profile {
        Profile::PowerSaver => ("Временный режим экономии энергии", colors.accent),
        Profile::Balanced => ("Текущий системный режим", colors.secondary),
        Profile::Performance => ("Feral GameMode на время игры", colors.accent),
        Profile::Custom => ("Режим питания и приоритет CPU", colors.secondary),
    };
    let mark = container(Space::new(12, 12)).style(move |_| {
        let border = rounded_border(if selected { accent } else { colors.muted }, 6);
        let style = container::Style::default().border(border);
        if selected {
            style.background(accent)
        } else {
            style
        }
    });
    button(
        column![
            row![
                text(profile.to_string())
                    .font(HEADING)
                    .size(16)
                    .width(Length::Fill),
                mark,
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            colors.muted(description),
        ]
        .spacing(7),
    )
    .on_press(Message::SelectProfile(profile))
    .width(Length::FillPortion(1))
    .height(90)
    .padding([13, 15])
    .style(move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            text_color: colors.text,
            border: rounded_border(if selected { accent } else { colors.border }, 12),
            background: Some(
                if hovered || selected {
                    colors.raised
                } else {
                    colors.surface
                }
                .into(),
            ),
            ..button::Style::default()
        }
    })
    .into()
}

fn profiles(state: &State, colors: Colors) -> Element<'_, Message> {
    let card = |profile| profile_card(profile, state.profile == Some(profile), colors);
    let [saver, balanced, performance, custom] = Profile::ALL;
    let mut page = column![
        column![
            heading("Профили"),
            colors.muted("Выберите профиль для параметров запуска конкретной игры в Steam."),
        ]
        .spacing(7),
        column![
            row![card(saver), card(balanced)].spacing(12),
            row![card(performance), card(custom)].spacing(12),
        ]
        .spacing(12),
    ]
    .spacing(18);

    if let Some(profile) = state.profile {
        let settings = profile.settings(state.custom);
        let mut setup = column![text("Параметры запуска Steam").font(HEADING).size(19)].spacing(12);
        if profile == Profile::Custom {
            setup = setup.push(
                row![
                    column![
                        colors.muted("Режим"),
                        pick_list(Mode::ALL, Some(state.custom.mode), Message::SelectMode)
                            .width(Length::Fill)
                            .padding(9)
                            .style(move |_, status| colors.pick_style(status)),
                    ]
                    .width(Length::FillPortion(1))
                    .spacing(6),
                    column![
                        colors.muted("Приоритет CPU"),
                        pick_list(
                            Priority::ALL,
                            Some(state.custom.priority),
                            Message::SelectPriority
                        )
                        .width(Length::Fill)
                        .padding(9)
                        .style(move |_, status| colors.pick_style(status)),
                    ]
                    .width(Length::FillPortion(1))
                    .spacing(6),
                ]
                .spacing(12),
            );
        }
        let command = container(
            text(settings.steam_options())
                .font(Font::MONOSPACE)
                .size(13),
        )
        .style(move |_| {
            container::Style::default()
                .background(colors.background)
                .border(rounded_border(colors.border, 8))
        })
        .width(Length::Fill)
        .padding(12);
        setup = setup.push(command);
        let copy_label = if state.copied {
            "Скопировано"
        } else {
            "Скопировать команду"
        };
        setup = setup.push(colors.action(copy_label, Message::CopyOptions, true));
        setup = setup.push(colors.muted(
            "В свойствах игры откройте «Параметры запуска» и вставьте команду. Если там уже есть команда, сохраните её отдельно. Чтобы отключить профиль, очистите поле или верните прежнюю команду.",
        ));
        if settings.mode.needs_power_profiles() {
            setup =
                setup.push(colors.muted("Для этого режима Steam нужен доступ к powerprofilesctl."));
        }
        if settings.mode == Mode::GameMode {
            setup =
                setup.push(colors.muted(
                    "Если gamemoderun недоступен в Steam, игра запустится обычным способом.",
                ));
        }
        page = page.push(colors.panel(setup).width(Length::Fill).padding(18));
    }

    page.into()
}

fn page_scroll() -> scrollable::Id {
    scrollable::Id::new("page")
}

pub fn view(state: &State) -> Element<'_, Message> {
    let colors = Colors::new(state.light);
    let page = match state.page {
        Page::Overview => overview(state, colors),
        Page::Games => games(state, colors),
        Page::Profiles => profiles(state, colors),
        Page::Benchmark => column![
            heading("Benchmark"),
            colors.muted("Запишите два CSV-лога MangoHud в одинаковых игровых условиях. Введите полные пути к файлам."),
            text("Без оптимизации"),
            text_input("/home/user/baseline.csv", &state.baseline).on_input(Message::Baseline),
            text("С оптимизацией"),
            text_input("/home/user/optimized.csv", &state.optimized).on_input(Message::Optimized),
            colors.action("Сравнить", Message::CompareBenchmark, true),
            text(state.benchmark_result.as_str()),
            colors.muted("Нижний 1% периодических замеров FPS не равен покадровому 1% Low."),
        ].spacing(14).into(),
    };
    let page = scrollable(
        container(
            container(page)
                .width(Length::Fill)
                .max_width(1040)
                .padding(26),
        )
        .center_x(Length::Fill),
    )
    .id(page_scroll())
    .width(Length::Fill)
    .height(Length::Fill);
    row![sidebar(state, colors), page]
        .height(Length::Fill)
        .into()
}
