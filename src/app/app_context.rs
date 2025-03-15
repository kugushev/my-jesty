mod buttons_tracker;
mod deferred_gfx_tasks;

use crate::app::app_context::buttons_tracker::ButtonsTracker;
use crate::app::app_context::deferred_gfx_tasks::DeferredGfxTasks;
use crate::app::app_state::AppStateIntent;
use crate::app::common::sprites_cache::SpritesCache;
use crate::utils::SimpleRand;
use pd::system::System;
use crate::app::home::campaigns::Campaigns;

pub struct AppContext {
    delta_time: f32,
    next_scene: Option<AppStateIntent>,
    buttons_tracker: ButtonsTracker,
    random: SimpleRand,
    sprites_cache: SpritesCache,
    deferred_gfx_tasks: DeferredGfxTasks,
}

impl AppContext {
    pub fn delta_time(&self) -> f32 {
        self.delta_time
    }

    pub fn buttons_tracker(&self) -> &ButtonsTracker {
        &self.buttons_tracker
    }

    pub fn random(&mut self) -> &mut SimpleRand {
        &mut self.random
    }

    pub fn open_scene(&mut self, scene: AppStateIntent) {
        if let Some(current) = &self.next_scene {
            println!("Warn: scene intent is already added {:?}", current);
            return;
        }

        self.next_scene = Some(scene);
    }

    pub fn sprites_cache(&mut self) -> &mut SpritesCache {
        &mut self.sprites_cache
    }

    pub fn gfx(&mut self) -> &mut DeferredGfxTasks {
        &mut self.deferred_gfx_tasks
    }

    pub(super) fn new() -> Self {
        Self {
            delta_time: 0.0,
            next_scene: None,
            buttons_tracker: Default::default(),
            random: SimpleRand::new(System::Cached().current_time_ms() as i32),
            sprites_cache: Default::default(),
            deferred_gfx_tasks: Default::default(),
        }
    }

    pub(super) fn before_update(&mut self) {
        let system = System::Cached();
        self.delta_time = system.elapsed_time_secs();
        system.reset_elapsed_time();

        self.next_scene = None;

        self.buttons_tracker.update();
    }

    pub(super) fn after_update(&mut self) -> Option<AppStateIntent> {
        self.deferred_gfx_tasks.process_deferred();

        self.next_scene
    }
}
