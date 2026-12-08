//! # Form Component
//!
//! Provides the UI layout and handles all form data

use async_std;
use iced::widget::{Column, Row, button, container, text, text_input};
use iced::{Alignment, Color, Element, Task};
use rkyv::{Archive, Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Default, Debug, Clone)]
pub struct Form {
    title: String,
    image: Option<PathBuf>,
    description: String,
    tags: String,
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct CreateMemory {
    id: [u8; 16],
    title: String,
    image: Vec<u8>,
    description: String,
    tags: Vec<String>,
    created_at: i64,
}

#[derive(Debug, Clone)]
pub(crate) enum MsgForm {
    TitleChanged(String),
    DescriptionChanged(String),
    TagChanged(String),
    ImageChanged(Option<PathBuf>),
    OpenImagePicker,
}

impl Form {
    pub fn form_update(&mut self, message: MsgForm) -> Task<MsgForm> {
        match message {
            MsgForm::TitleChanged(title) => {
                self.title = title;

                Task::none()
            }
            MsgForm::DescriptionChanged(description) => {
                self.description = description;

                Task::none()
            }
            MsgForm::TagChanged(tag) => {
                self.tags = tag;

                Task::none()
            }
            MsgForm::ImageChanged(path) => {
                self.image = path;

                if let Some(_path) = &self.image {}

                Task::none()
            }
            MsgForm::OpenImagePicker => Task::perform(Form::pick_image(), MsgForm::ImageChanged),
        }
    }

    pub fn form_view(&self) -> Element<'_, MsgForm> {
        let image_picker = Row::new()
            .push(
                button("Select Image")
                    .on_press(MsgForm::OpenImagePicker)
                    .style(|_theme, _status| button::Style {
                        background: Some(iced::Background::Color(Color::from_rgb8(19, 82, 36))),
                        text_color: Color::WHITE,
                        border: iced::Border {
                            radius: 6.0.into(),
                            ..iced::Border::default()
                        },
                        ..button::Style::default()
                    }),
            )
            .push(text(
                self.image
                    .as_deref()
                    .and_then(|f| {
                        let truncate_at_character = 20;
                        let name = f.file_name()?.to_str()?;

                        if name.chars().count() > truncate_at_character {
                            let truncate =
                                name.chars().take(truncate_at_character).collect::<String>();
                            Some(format!("{}...", truncate))
                        } else {
                            Some(name.to_string())
                        }
                    })
                    .unwrap_or("No image selected".to_string()),
            ))
            .align_y(Alignment::Center)
            .spacing(8);

        let form = container(
            Column::new()
                .spacing(20)
                .align_x(Alignment::Center)
                .push(text_input("Title...", &self.title).on_input(MsgForm::TitleChanged))
                .push(
                    text_input("Description...", &self.description)
                        .on_input(MsgForm::DescriptionChanged),
                )
                .push(
                    text_input("Tags (comma-separated)...", &self.tags)
                        .on_input(MsgForm::TagChanged),
                )
                .push(image_picker)
                .push(if !self.form_validation() {
                    text("All fields need to be filled in").color(Color::from_rgb8(255, 0, 0))
                } else {
                    text("")
                }),
        );

        container(form).into()
    }

    // returns all data that is stored in the Form struct
    pub fn return_form_data(&self) -> &Self {
        self
    }

    // send data to Axum using the CreateMemory struct
    // this is for creating the form data to zero copy frameworks
    pub async fn to_memory(self) -> Result<Vec<u8>, String> {
        let form_data = self.return_form_data();

        let memory = CreateMemory {
            id: Uuid::now_v7().into_bytes(),
            title: self.title.clone(),
            image: async_std::fs::read(self.image.as_ref().ok_or("There is no image")?)
                .await
                .map_err(|err| err.to_string())?,
            description: self.description.clone(),
            tags: form_data
                .tags
                .split(",")
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect::<Vec<String>>(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|err| err.to_string())?
                .as_millis() as i64,
        };

        let z =
            rkyv::to_bytes::<rkyv::rancor::Error>(&memory).map_err(|error| error.to_string())?;

        println!("data: Data received successfully");

        Ok(Vec::from(z))
    }

    // runs form validation on all input boxes including image picker
    pub fn form_validation(&self) -> bool {
        if !self.title.trim().is_empty()
            && !self.description.trim().is_empty()
            && !self.tags.trim().is_empty()
            && !self.image.is_none()
        {
            true
        } else {
            false
        }
    }

    // pick an image but must be png, jpg or jpeg
    async fn pick_image() -> Option<PathBuf> {
        let file = rfd::AsyncFileDialog::new()
            .add_filter("*.png", &["png", "jpg", "jpeg"])
            .set_directory("/")
            .pick_file()
            .await;

        file.map(|f| f.path().to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_form_validation_returns_false_when_all_fields_blank() {
        let form = Form::default();

        assert_eq!(form.form_validation(), false);
    }

    #[test]
    fn test_form_validation_returns_true_when_all_fields_are_not_blank() {
        let mut form = Form::default();

        let _ = form.form_update(MsgForm::TitleChanged("My Title".to_string()));
        let _ = form.form_update(MsgForm::DescriptionChanged("My Description".to_string()));
        let _ = form.form_update(MsgForm::ImageChanged(Some(PathBuf::from("test.png"))));
        let _ = form.form_update(MsgForm::TagChanged("My tag".to_string()));

        assert_eq!(form.form_validation(), true);
    }

    #[test]
    fn test_cant_bypass_validation_rules_with_space_or_tab() {
        let mut form = Form::default();

        let _ = form.form_update(MsgForm::TitleChanged("  \t   ".to_string()));
        let _ = form.form_update(MsgForm::DescriptionChanged("  \t   ".to_string()));
        let _ = form.form_update(MsgForm::ImageChanged(Some(PathBuf::from("test.png"))));
        let _ = form.form_update(MsgForm::TagChanged("  \t   ".to_string()));

        assert_eq!(form.form_validation(), false);
    }

    #[test]
    fn test_missing_image() {
        let form = Form::default();

        let result = async_std::task::block_on(form.to_memory());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("There is no image")
        );
    }

    #[test]
    fn test_non_existing_file_path() {
        let mut form = Form::default();

        let _ = form.form_update(MsgForm::ImageChanged(Some(PathBuf::from(
            "non_existing.png",
        ))));

        let result = async_std::task::block_on(form.to_memory());
        assert!(result.is_err())
    }
}
