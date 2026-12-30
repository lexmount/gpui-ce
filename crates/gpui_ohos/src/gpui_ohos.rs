#![cfg(target_env = "ohos")]
//! OpenHarmony ability and XComponent backend for GPUI-CE.

pub use openharmony_ability::OpenHarmonyApp;

mod ohos;

pub use gpui::*;
pub use ohos::{current_platform, try_current_platform, PlatformOptions};

pub use ohos::{RawFileAssets, ResourceBridgePlugin};

#[cfg(feature = "native-input")]
pub use ohos::{NativePointerPosition, NativeScrollDelta};

#[cfg(feature = "audio")]
pub use ohos::{
    AudioBridgePlugin, NativeAudioError, NativeAudioPlayer, NativeAudioPlayerOptions,
    NativeAudioService,
};
