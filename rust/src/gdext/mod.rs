mod client;
mod display;

pub use display::BufferedTexture;

use crate as m8;

use godot::prelude::Color as GodotColor;
use godot::prelude::*;
use m8::Color;

const FONT_BITMAP_SIZE: (u8, u8) = (16, 8);

pub const GIT_VERSION: &str = git_version::git_version!();

struct LibM8Godot;

#[gdextension]
unsafe impl ExtensionLibrary for LibM8Godot {
    fn on_stage_init(stage: InitStage) {
        if stage == InitStage::MainLoop {
            godot_print!("loaded libm8 ({GIT_VERSION})");
        }
    }
}

impl GodotConvert for Color {
    type Via = GodotColor;

    fn godot_shape() -> godot::meta::shape::GodotShape {
        GodotColor::godot_shape()
    }
}

impl ToGodot for Color {
    type Pass = godot::meta::conv::ByValue;

    fn to_godot(&self) -> Self::Via {
        GodotColor::from_rgba8(self.r, self.g, self.b, 255)
    }
}

#[derive(GodotClass)]
#[class(no_init)]
pub struct LibM8;

#[godot_api]
impl LibM8 {
    #[constant]
    const KEY_UP: u8 = crate::Key::UP;
    #[constant]
    const KEY_DOWN: u8 = crate::Key::DOWN;
    #[constant]
    const KEY_LEFT: u8 = crate::Key::LEFT;
    #[constant]
    const KEY_RIGHT: u8 = crate::Key::RIGHT;
    #[constant]
    const KEY_OPTION: u8 = crate::Key::OPTION;
    #[constant]
    const KEY_SHIFT: u8 = crate::Key::SHIFT;
    #[constant]
    const KEY_EDIT: u8 = crate::Key::EDIT;
    #[constant]
    const KEY_PLAY: u8 = crate::Key::PLAY;

    #[constant]
    const FONT_M01_NORMAL: u8 = 0;
    #[constant]
    const FONT_M01_BIG: u8 = 1;
    #[constant]
    const FONT_M02_NORMAL: u8 = 2;
    #[constant]
    const FONT_M02_BOLD: u8 = 3;
    #[constant]
    const FONT_M02_HUGE: u8 = 4;
}

#[godot_api(secondary)]
impl LibM8 {
    /// Returns a list of available serial ports.
    #[func]
    fn list_serial_ports(#[opt(default = true)] show_valid_only: bool) -> Array<GString> {
        let vec = crate::list_serial_port_names(show_valid_only);
        vec.into_iter()
            .map(|s| GString::from(&s))
            .collect::<Array<GString>>()
    }

    #[func]
    fn is_valid_serial_port(path: GString) -> bool {
        crate::serial::is_valid_serial_port_path(path.to_string().as_str())
    }

    #[func]
    fn list_audio_input_devices() -> Array<GString> {
        let vec = crate::audio::input_device_names().unwrap_or_else(|e| {
            godot_error!("Failed to get audio input device names: {}", e.to_string());
            vec![]
        });
        vec.iter()
            .map(|s| GString::from(s))
            .collect::<Array<GString>>()
    }
}
