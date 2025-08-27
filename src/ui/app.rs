use iced::{
    Application, Button, Column, Command, Container, Element,
    Length, Row, Scrollable, Text,
};
use std::path::PathBuf;

use crate::database::connection::DatabaseManager;
use crate::database::models::Configuration;
use crate::core::config_manager::ConfigManager;

#[derive(Debug, Clone)]
pub enum Message {
    AddConfig,
    SelectFile(PathBuf),
    ConfigSelected(i64),
    DeleteConfig(i64),
    Refresh,
}

pub struct MultiConfApp {
    config_manager: ConfigManager,
    configurations: Vec<Configuration>,
}

impl Application for MultiConfApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let db_manager = DatabaseManager::new("multi_conf_manager.db")
            .expect("Failed to initialize database");
        
        db_manager.run_migrations()
            .expect("Failed to run migrations");
            
        let config_manager = ConfigManager::new(db_manager);
        let configurations = config_manager.get_all_configurations()
            .unwrap_or_default();

        (
            Self {
                config_manager,
                configurations,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "MultiConfManager".to_string()
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::AddConfig => {
                Command::none()
            }
            Message::SelectFile(file_path) => {
                let file_name = file_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                if let Ok(_) = self.config_manager.add_configuration(
                    file_name,
                    file_path,
                    None,
                ) {
                    self.refresh_configurations();
                }
                Command::none()
            }
            Message::ConfigSelected(_id) => {
                Command::none()
            }
            Message::DeleteConfig(id) => {
                if let Ok(_) = self.config_manager.delete_configuration(id) {
                    self.refresh_configurations();
                }
                Command::none()
            }
            Message::Refresh => {
                self.refresh_configurations();
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Self::Message> {
        let header = Row::new()
            .spacing(10)
            .push(
                Button::new("➕ Add Config")
                    .on_press(Message::AddConfig)
                    .padding(10),
            )
            .push(
                Button::new("🔄 Refresh")
                    .on_press(Message::Refresh)
                    .padding(10),
            );

        let mut config_list = Column::new()
            .spacing(10)
            .padding(10);

        for config in self.configurations.iter() {
            let config_row = Row::new()
                .spacing(10)
                .push(
                    Column::new()
                        .push(Text::new(format!("📄 {}", config.name)).size(16))
                        .push(Text::new(config.file_path.to_string_lossy()).size(12))
                        .push(Text::new(format!("Modified: {}", config.updated_at.format("%Y-%m-%d %H:%M"))).size(10))
                        .width(Length::Fill),
                )
                .push(
                    Button::new("📁")
                        .on_press(Message::ConfigSelected(config.id.unwrap_or(0)))
                        .padding(5),
                )
                .push(
                    Button::new("🗑️")
                        .on_press(Message::DeleteConfig(config.id.unwrap_or(0)))
                        .padding(5),
                );

            config_list = config_list.push(config_row);
        }

        let scrollable_list = Scrollable::new(config_list)
            .width(Length::Fill)
            .height(Length::Fill);

        let content = Column::new()
            .spacing(20)
            .padding(20)
            .push(header)
            .push(scrollable_list)
            .push(Text::new(format!("Status: {} configurations managed", self.configurations.len())));

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl MultiConfApp {
    fn refresh_configurations(&mut self) {
        self.configurations = self.config_manager.get_all_configurations()
            .unwrap_or_default();
    }
}