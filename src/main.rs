pub mod ui;
pub mod core;
pub mod database;
pub mod utils;

use crate::ui::app::MultiConfApp;
use iced::{Application, Settings};

fn main() -> iced::Result {
    MultiConfApp::run(Settings::default())
}
