use crate::app::app_context::AppContext;

#[derive(Clone)]
pub struct Cooldown {
    value: f32,
    timeout: f32,
}

impl Cooldown {
    pub fn ready(timeout: f32) -> Cooldown {
        Self {
            value: 0.0,
            timeout,
        }
    }

    pub fn waiting(timeout: f32) -> Cooldown {
        Self {
            value: timeout,
            timeout,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.value <= 0.0
    }

    pub fn reset(&mut self) {
        self.value = self.timeout;
    }

    pub fn left(&self) -> f32 {
        self.value
    }

    pub fn update(&mut self, app_ctx: &mut AppContext) {
        if self.is_ready() {
            return;
        }

        self.value -= app_ctx.delta_time();
    }
}
