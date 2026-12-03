mod benchmark;
mod monitor;
mod profiles;
mod steam;
mod ui;

fn main() -> iced::Result {
    iced::application("LinuxBooster", ui::update, ui::view)
        .subscription(ui::subscription)
        .theme(ui::theme)
        .window(iced::window::Settings {
            size: iced::Size::new(1050.0, 720.0),
            min_size: Some(iced::Size::new(780.0, 510.0)),
            ..Default::default()
        })
        .run()
}
