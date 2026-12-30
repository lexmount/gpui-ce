#[cfg(feature = "audio")]
mod audio;
mod capture_pixels;
mod clipboard;
mod credentials;
mod cursor_visibility;
mod device;
mod dispatcher;
mod display;
mod file_access;
mod frame_delivery;
mod frame_demand;
mod keyboard;
mod launch;
mod mouse_buttons;
#[cfg(feature = "native-vsync")]
mod native_frames;
mod platform;
mod platform_options;
#[cfg(feature = "native-input")]
mod pointer_position;
mod presentation;

mod raw_file_assets;

mod screen_capture;
#[cfg(feature = "native-input")]
mod scroll_input;
mod scroll_packet;
mod task_queue;
mod text_system;
mod touch_scroll;
mod viewport;

mod window;
mod window_manipulation;
mod window_state;
mod worker_state;
mod workers;

use openharmony_ability::OpenHarmonyApp;

pub use platform_options::PlatformOptions;

pub fn try_current_platform(
    app: OpenHarmonyApp,
    options: PlatformOptions,
) -> anyhow::Result<std::rc::Rc<dyn gpui::Platform>> {
    Ok(std::rc::Rc::new(platform::OhosPlatform::new(app, options)?))
}

pub fn current_platform(app: OpenHarmonyApp, _headless: bool) -> std::rc::Rc<dyn gpui::Platform> {
    std::rc::Rc::new(
        platform::OhosPlatform::new(app, PlatformOptions::default())
            .inspect_err(|err| {
                log::error!("Failed to initialize OHOS platform: {}", err);
            })
            .unwrap_or_else(|_| panic!("Failed to initialize OHOS platform")),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowVisibility {
    Visible,
    Hidden,
}
pub use openharmony_ability_plugin_resource::ResourceBridgePlugin;
pub use raw_file_assets::RawFileAssets;

#[cfg(feature = "native-input")]
pub use pointer_position::NativePointerPosition;
#[cfg(feature = "native-input")]
pub use scroll_input::NativeScrollDelta;

#[cfg(feature = "audio")]
pub use audio::{
    AudioBridgePlugin, NativeAudioError, NativeAudioPlayer, NativeAudioPlayerOptions,
    NativeAudioService,
};
