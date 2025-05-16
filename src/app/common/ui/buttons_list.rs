use crate::app::app_context::AppContext;
use crate::app::common::ui::{LineGen, UI_LINE_HEIGHT};
use crate::utils::ThatIsFine;
use alloc::string::String;
use alloc::vec::Vec;
use pd::graphics::api::Cache;
use pd::graphics::color::Color;
use pd::graphics::Graphics;

pub struct ButtonsList {
    items: Vec<String>,
    selected: usize,
    view_shift_y: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

pub enum ButtonsAction {
    None,
    Changed,
    Clicked,
}

impl ButtonsList {
    pub fn new(items: Vec<String>, x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            items,
            selected: 0,
            view_shift_y: 0,
            x,
            y,
            width,
            height,
        }
    }

    pub fn index(&self) -> usize {
        self.selected
    }

    pub fn update(&mut self, app_ctx: &mut AppContext) -> ButtonsAction {
        self.handle_input(app_ctx)
    }

    fn handle_input(&mut self, app_ctx: &mut AppContext) -> ButtonsAction {
        let tracker = app_ctx.buttons_tracker();

        if tracker.a().pressed_this_frame() {
            ButtonsAction::Clicked
        } else if tracker.up().pressed_this_frame() {
            if self.selected == 0 {
                self.selected = self.items.len() - 1;
            } else {
                self.selected = self.selected - 1;
            }
            ButtonsAction::Changed
        } else if tracker.down().pressed_this_frame() {
            self.selected = self.selected + 1;
            if self.selected >= self.items.len() {
                self.selected = 0;
            }
            ButtonsAction::Changed
        } else {
            ButtonsAction::None
        }
    }

    pub fn draw(&mut self, gfx: &mut Graphics<Cache>) {
        let selected_y_start = self.y + self.selected as i32 * LineGen::line_height();
        let selected_y_end = selected_y_start + LineGen::line_height();

        if selected_y_end > self.y + self.height - self.view_shift_y {
            self.view_shift_y = selected_y_end - (self.y + self.height);
        } else if selected_y_start < self.y - self.view_shift_y {
            self.view_shift_y = selected_y_start - self.y;
        }

        let mut line = LineGen::new(self.y - self.view_shift_y);
        let mut i = 0;
        for item in self.items.iter() {
            let is_selected = self.selected == i;
            self.draw_button(gfx, &mut line, item, is_selected);
            i += 1;
        }
    }

    fn draw_button(
        &self,
        gfx: &Graphics<Cache>,
        line: &mut LineGen,
        text: &String,
        is_selected: bool,
    ) {
        let button_width = self.width;
        let start_x = self.x;
        let start_y = line.next();

        // clipping
        if start_y > self.y + self.height {
            return;
        } else if start_y + UI_LINE_HEIGHT < self.y {
            return;
        }

        if is_selected {
            gfx.draw_rect(
                start_x,
                start_y,
                button_width,
                LineGen::line_height(),
                Color::BLACK.into(),
            );
        }

        let margin_x = 5;
        let margin_y = 2;
        gfx.draw_text(text, start_x + margin_x, start_y + margin_y)
            .fine();
    }
}
