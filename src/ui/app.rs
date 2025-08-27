use iced::{
    Application, Command, Element, Length,
    widget::{Button, Column, Container, Row, Scrollable, Text},
};
use std::path::PathBuf;

use crate::core::config_manager::ConfigManager;

#[derive(Debug, Clone)]
pub enum Message {
    AddConfig,
    SelectFile(PathBuf),
    ConfigSelected(String),
    DeleteConfig(String),
    Refresh,
}

pub struct MultiConfApp {
    config_manager: ConfigManager,
}

impl Application for MultiConfApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let config_manager = ConfigManager::new()
            .expect("Failed to initialize config manager");

        (
            Self {
                config_manager,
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

                if let Ok(_config_id) = self.config_manager.add_configuration(
                    file_name,
                    file_path,
                    None,
                ) {
                    // 配置已添加到内存中并保存
                }
                Command::none()
            }
            Message::ConfigSelected(_id) => {
                Command::none()
            }
            Message::DeleteConfig(id) => {
                if let Ok(_) = self.config_manager.delete_configuration(&id) {
                    // 配置已删除
                }
                Command::none()
            }
            Message::Refresh => {
                if let Ok(_) = self.config_manager.reload_config() {
                    // 配置已刷新
                }
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let configurations = self.config_manager.get_all_configurations();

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

        for config in configurations.iter() {
            let config_row = Row::new()
                .spacing(10)
                .push(
                    Column::new()
                        .push(Text::new(format!("📄 {}", config.name)).size(16))
                        .push(Text::new(config.file_path.to_string_lossy()).size(12))
                        .push(Text::new(format!("Modified: {} • {} versions", 
                            config.updated_at.format("%Y-%m-%d %H:%M"),
                            config.versions.len()
                        )).size(10))
                        .width(Length::Fill),
                )
                .push(
                    Button::new("📁")
                        .on_press(Message::ConfigSelected(config.id.clone()))
                        .padding(5),
                )
                .push(
                    Button::new("🗑️")
                        .on_press(Message::DeleteConfig(config.id.clone()))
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
            .push(Text::new(format!("Status: {} configurations managed", configurations.len())));

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}