use gpui::PlatformTextSystem;
use gpui_parley::ParleyTextSystem;
use gpui_render::SwashGlyphRasterizer;

pub(super) fn new() -> anyhow::Result<ParleyTextSystem> {
    let system = ParleyTextSystem::new(SwashGlyphRasterizer::default())
        .with_system_fallback_family("HarmonyOS Sans")
        .with_fallback_families([
            "HarmonyOS Sans",
            "HarmonyOS Sans SC",
            "Noto Sans CJK SC",
            "Noto Color Emoji",
        ]);
    let fonts = std::fs::read_dir("/system/fonts")?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            matches!(
                p.extension().and_then(|s| s.to_str()),
                Some("ttf" | "otf" | "ttc")
            )
        })
        .filter_map(|p| std::fs::read(p).ok().map(std::borrow::Cow::Owned))
        .collect();
    system.add_fonts(fonts)?;
    Ok(system)
}
