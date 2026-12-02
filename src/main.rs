mod monitor;
mod profiles;
mod steam;
mod ui;

fn main() -> iced::Result {
    iced::application("LinuxBooster", ui::update, ui::view)
        .subscription(ui::subscription)
        .theme(ui::theme)
        .run()
}
