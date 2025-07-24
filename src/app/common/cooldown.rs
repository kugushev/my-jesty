use crate::app::app_context::AppContext;

#[derive(Clone)]
pub struct Cooldown {
    value: f32,
    timeout: f32,
}

impl Cooldown {
    pub fn over(timeout: f32) -> Cooldown {
        Self {
            value: 0.0,
            timeout,
        }
    }

    pub fn not_over(timeout: f32) -> Cooldown {
        Self {
            value: timeout,
            timeout,
        }
    }

    pub fn is_over(&self) -> bool {
        self.value <= 0.0
    }

    pub fn reset(&mut self) {
        self.value = self.timeout;
    }

    pub fn left(&self) -> f32 {
        self.value
    }

    pub fn update(&mut self, app_ctx: &mut AppContext) {
        if self.is_over() {
            return;
        }

        self.value -= app_ctx.delta_time();
    }
}
