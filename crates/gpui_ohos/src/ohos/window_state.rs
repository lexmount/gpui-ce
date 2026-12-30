//! Window geometry retained across native surface changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeWindowState {
    pub left: i64,
    pub top: i64,
    pub width: i64,
    pub height: i64,
    pub maximized: bool,
    pub fullscreen: bool,
}
