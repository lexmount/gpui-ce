# GPUI-CE on OpenHarmony

This backend adapts [ohos-rs/gpui-ohos at df3cc81](https://github.com/ohos-rs/gpui-ohos/tree/df3cc81c5b741452ba707a8777ba73712ec8efb6)
under MIT OR Apache-2.0. The included licenses cover the imported platform code
and the GLES adapter workaround in gpui_wgpu. The GPUI core, renderer, text
layout and glyph rasterizer come from this CE workspace.

## Host contract

Use the [ability host](https://github.com/ohos-rs/gpui-ohos/tree/df3cc81c5b741452ba707a8777ba73712ec8efb6/example/ohos)
with its matching ArkTS plugins. The NativeAbility, DefaultXComponent and
Rust cdylib must use the same module name. Keep the N-API build setup.
The native window belongs to the ability. Run the application once on the
ability thread and keep its handle alive across surface changes.

Use the same revision of gpui-ce and gpui_ce_platform. On OHOS, the latter
accepts the OpenHarmonyApp supplied by the ability. Add gpui-ce-ohos directly
for optional features such as api-26, native-input, native-vsync and audio.
The ability and plugin beta versions are pinned because their window APIs vary.

```rust,ignore
use gpui::{AppContext, ApplicationHandle, WindowOptions};
use std::cell::RefCell;

thread_local! {
    static HANDLE: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

#[openharmony_ability_derive::ability]
fn openharmony_app(app: openharmony_ability::OpenHarmonyApp) {
    let handle = gpui_platform::application(app).run(|cx| {
        cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| RootView::new(window, cx))
        }).expect("open main window");
        cx.activate(true);
    });
    HANDLE.with(|slot| slot.replace(Some(handle)));
}
```

Replace RootView with the application's CE view. For fallible setup use
gpui_platform::try_current_platform followed by gpui::Application::with_platform.
A headless constructor is unavailable. The backend needs a live ability.

## Checks

With the OHOS NDK compiler, archiver, bindgen sysroot and Rust target configured,
run from the repository root.

```sh
cargo check --locked --target aarch64-unknown-linux-ohos -p gpui_ce_platform --features wayland,x11
cargo check --locked --target aarch64-unknown-linux-ohos -p gpui-ce-ohos --all-features --tests
cargo tree --locked --target aarch64-unknown-linux-ohos -p gpui_ce_platform -e normal --depth 1
```

The tree should select gpui-ce-ohos even with Linux features enabled.
For a runtime check, launch a signed device HAP or emulator debug HAP,
verify text and icons on the first frame, type into a focused field,
switch tabs, and background and restore the ability. Check that the first
frame after a scene change contains the new instance data. OHOS GLES needs
the data texture copy submitted before the draws that consume it.

Tested with the API 26 ARM64 phone emulator and GLES. Device Vulkan,
physical keyboard layouts, multi-window behavior and privileged services
need separate testing. Clipboard access depends on the host's permissions.
The backend currently loads system font files into memory at startup.
