use pd::controls::buttons::PDButtonsExt;
use pd::controls::peripherals::Buttons;

#[derive(Default)]
pub struct ButtonsTracker {
    up: PressedButton,
    down: PressedButton,
    left: PressedButton,
    right: PressedButton,
    a: PressedButton,
    b: PressedButton,
}

impl ButtonsTracker {
    pub(super) fn update(&mut self) {
        let buttons = Buttons::Cached().get();

        handle(&mut self.up, buttons.current.up());
        handle(&mut self.down, buttons.current.down());
        handle(&mut self.left, buttons.current.left());
        handle(&mut self.right, buttons.current.right());
        handle(&mut self.a, buttons.current.a());
        handle(&mut self.b, buttons.current.b());
    }

    pub fn up(&self) -> PressedButton {
        self.up
    }

    pub fn down(&self) -> PressedButton {
        self.down
    }

    pub fn left(&self) -> PressedButton {
        self.left
    }

    pub fn right(&self) -> PressedButton {
        self.right
    }

    pub fn a(&self) -> PressedButton {
        self.a
    }

    pub fn b(&self) -> PressedButton {
        self.b
    }
}

fn handle(field: &mut PressedButton, pressed: bool) {
    if pressed {
        field.this_frame = !field.pressed;
        field.pressed = true;
    } else {
        field.pressed = false;
        field.this_frame = false;
    }
}

#[derive(Copy, Clone, Default)]
pub struct PressedButton {
    pressed: bool,
    this_frame: bool,
}

impl PressedButton {
    pub fn pressed_this_frame(&self) -> bool {
        self.this_frame
    }

    pub fn pressed(&self) -> bool {
        self.pressed
    }
}
