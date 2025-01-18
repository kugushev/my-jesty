#![no_std]
extern crate alloc;

#[macro_use]
extern crate playdate as pd;

use alloc::borrow::Cow;
use alloc::format;
use alloc::vec::Vec;
use core::ffi::*;
use core::ptr::NonNull;
use pd::controls::buttons::{IterSingleButtons, PDButtonsExt, PDButtonsIter};
use pd::controls::peripherals::Buttons;
use pd::display::Display;
use pd::fs::Path;
use pd::graphics::bitmap::*;
use pd::graphics::*;
use pd::sound::player::sp::Player;
use pd::sound::player::{sp, Repeat, SamplePlayer};
use pd::sound::sample::Sample;
use pd::sprite;
use pd::sprite::*;
use pd::sys::ffi::*;
use pd::sys::EventLoopCtrl;
use pd::system::event::*;
use pd::system::update::*;
use pd::system::System;

struct Point<T> {
    x: T,
    y: T,
}

/// Game state
struct State {
    rotation: c_float,
    bitmap: Option<Bitmap>,
    sprite: Option<Sprite>,
    velocity: Point<c_float>,
    player: Option<Player<sp::api::Cache>>,
}

const CENTER_X: u32 = LCD_COLUMNS / 2;
const CENTER_Y: u32 = LCD_ROWS / 2;

impl State {
    fn new() -> Self {
        // TODO: Init the state

        Self {
            rotation: 0.0,
            bitmap: None,
            sprite: None,
            velocity: Point { x: 100.0, y: 100.0 },
            player: None,
        }
    }

    /// System event handler
    fn event(&'static mut self, event: SystemEvent) -> EventLoopCtrl {
        match event {
            // Initial setup
            SystemEvent::Init => {
                // Set FPS to 30
                Display::Default().set_refresh_rate(30.0);

                let bitmap = Bitmap::load("assets/img/scrollbg.png").expect("bitmap");

                let sprite: Sprite = Sprite::new();

                sprite.set_draw_mode(BitmapDrawMode::Copy);
                sprite.set_image(&bitmap, BitmapFlip::Unflipped);
                sprite.move_to(CENTER_X as _, CENTER_Y as _);
                sprite.add();

                self.sprite = Some(sprite);
                self.bitmap = Some(bitmap);

                const SOUND_PATH: &Path = "assets/sfx/main_theme.wav";

                let player = Player::<sp::api::Cache>::new();
                if let Ok(player) = player {
                    let sample = Sample::new_from_file(SOUND_PATH);
                    if let Ok(sample) = sample {
                        player.set_sample(&sample);

                        // Start playback
                        player.play(Repeat::LoopsEndlessly, 1.0);
                        self.player = Some(player);
                        println!("Should be ok");
                    } else {
                        println!("Asset not found");
                    }
                } else {
                    println!("No Player found");
                }

                // Register our update handler that defined below
                self.set_update_handler();

                println!("Game init complete");
            }
            // TODO: React to other events
            _ => {}
        }
        EventLoopCtrl::Continue
    }
}

impl Update for State {
    /// Updates the state
    fn update(&mut self) -> UpdateCtrl {
        sprite::update_and_draw_sprites();

        // Reuse bitmap:
        if let Some(bitmap) = self.bitmap.as_ref() {
            self.rotation += 1.0;
            if self.rotation > 360.0 {
                self.rotation = 0.0;
            }

            // Draw bitmap rotated
            bitmap.draw_rotated(
                CENTER_X as _,
                CENTER_Y as _,
                self.rotation,
                0.5,
                0.5,
                1.0,
                1.0,
            );
        }

        // Move sprite
        if let Some(sprite) = self.sprite.as_ref() {
            let bounds = sprite.bounds();

            if bounds.x + bounds.width > LCD_COLUMNS as _ {
                self.velocity.x = 0.0;
            } else {
                self.velocity.x += System::Default().elapsed_time_secs()
            }

            if bounds.y + bounds.height > LCD_ROWS as _ {
                self.velocity.y = 0.0;
            } else {
                self.velocity.y += System::Default().elapsed_time_secs()
            }

            // if bounds.x < 0. || bounds.x + bounds.width > LCD_COLUMNS as _ {
            //     self.velocity.x = -1.0 ;
            // }
            //
            // if bounds.y < 0. || bounds.y + bounds.height > LCD_ROWS as _ {
            //     self.velocity.y = -self.velocity.y;
            // }

            sprite.move_to(self.velocity.x, self.velocity.y);
        }

        // State of the example app:
        let pos = Point::<i32> { x: 150, y: 203 };

        // Create cached end-points that we using every update
        let system = System::Cached();
        let graphics = Graphics::Cached();
        let buttons = Buttons::Cached();

        // Register update handler
        // Just to draw current playback position
        system.set_update_callback_boxed(
            move |(pos, buttons)| {
                // Get buttons state
                let buttons = buttons.get();

                // Render buttons state to string
                let text: Cow<str> = if buttons.current.is_empty() {
                    "[Press any button]".into()
                } else {
                    format!("{:?}", buttons.current.iter().singles().collect::<Vec<_>>()).into()
                };

                // Get width (screen-size) of text
                let font = Default::default();
                let text_width = graphics.get_text_width(&text, font, 0);
                // Render text
                graphics.draw_text(text, pos.x, pos.y);

                // Move the label position
                const SPEED: i32 = 4;
                if buttons.current.right() {
                    pos.x += SPEED;
                }
                if buttons.current.left() {
                    pos.x -= SPEED;
                }
                if buttons.current.up() {
                    pos.y -= SPEED;
                }
                if buttons.current.down() {
                    pos.y += SPEED;
                }

                if let Ok(text_width) = text_width {
                    // Check screen boundaries
                    if pos.x < 0 {
                        pos.x = 0
                    } else if pos.x > Display::COLUMNS as i32 - text_width {
                        pos.x = Display::COLUMNS as i32 - text_width
                    }
                    if pos.y < 0 {
                        pos.y = 0
                    } else if pos.y > Display::ROWS as i32 - 16 {
                        pos.y = Display::ROWS as i32 - 16
                    }
                }

                UpdateCtrl::Continue
            },
            (pos, buttons),
        );

        if let Some(player) = &mut self.player {
            let text = {
                let offset = player.offset();
                let length = player.length();
                format!("{:.2} / {:.2}", offset, length)
            };

            // Get width (screen-size) of text
            let text_width = text::get_text_width(&text, None, 0);

            if let Ok(text_width) = text_width {
                // Render text with current player position
                let x = 40 as c_int - text_width / 2;
                let y = 11 as _;
                text::draw_text(text, x, y);
            }
        }

        UpdateCtrl::Continue
    }
}

/// Entry point
#[unsafe(no_mangle)]
pub fn event_handler(
    _api: NonNull<PlaydateAPI>,
    event: SystemEvent,
    _sim_key_code: u32,
) -> EventLoopCtrl {
    // Unsafe static storage for our state.
    // Usually it's safe because there's only one thread.
    pub static mut STATE: Option<State> = None;
    if unsafe { STATE.is_none() } {
        let state = State::new();
        unsafe { STATE = Some(state) }
    }

    // Call state.event
    unsafe { STATE.as_mut().expect("impossible") }.event(event);

    Display::Default().set_refresh_rate(20.);

    EventLoopCtrl::Continue
}

// Needed for debug build, absolutely optional
ll_symbols!();
