use crate::components::modal::{Modal, MsgModal};
use iced::widget::{Column, button, container, stack};
use iced::{Alignment, Color, Element, Length, Task};

#[derive(Default)]
pub struct App {
    modal: Modal, // Bring the Modal struct into scope for the app
}
#[derive(Debug, Clone)]
pub enum Msg {
    Modal(MsgModal),
    ResetForm,
}

impl App {
    pub fn app_update(&mut self, message: Msg) -> Task<Msg> {
        match message {
            Msg::Modal(msg) => self.modal.modal_update(msg).map(Msg::Modal),
        }
    }

    pub fn app_view(&self) -> Element<'_, Msg> {
        let corner_button =
            button("+")
                .on_press(Msg::Modal(MsgModal::OpenModal))
                .style(|_theme, _status| button::Style {
                    background: Some(iced::Background::Color(Color::from_rgb(
                        19.0 / 255.0,
                        82.0 / 255.0,
                        36.0 / 255.0,
                    ))),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 6.0.into(),
                        ..iced::Border::default()
                    },
                    ..button::Style::default()
                });

        let main_content = container(Column::new().push(corner_button))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::Start)
            .padding(10);

        if !self.modal.show_modal {
            return main_content.into();
        };

        stack![main_content, self.modal.modal_view().map(Msg::Modal)].into()
    }
}
