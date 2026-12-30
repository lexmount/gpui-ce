pub(crate) struct LaunchState {
    surface_ready: bool,
    callback: Option<Box<dyn FnOnce()>>,
}

impl LaunchState {
    pub(crate) fn new(callback: Box<dyn FnOnce()>) -> Self {
        Self {
            surface_ready: false,
            callback: Some(callback),
        }
    }

    pub(crate) fn set_surface_ready(&mut self, ready: bool) {
        self.surface_ready = ready;
    }

    pub(crate) fn cancel(&mut self) {
        self.callback.take();
    }

    pub(crate) fn take_callback(&mut self, platform_ready: bool) -> Option<Box<dyn FnOnce()>> {
        if self.surface_ready && platform_ready {
            self.callback.take()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use super::LaunchState;

    fn counter_callback() -> (Arc<AtomicUsize>, Box<dyn FnOnce()>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let callback_calls = calls.clone();
        let callback = Box::new(move || {
            callback_calls.fetch_add(1, Ordering::SeqCst);
        });
        (calls, callback)
    }

    #[test]
    fn waits_for_surface_and_platform_readiness_in_either_order() {
        let (calls, callback) = counter_callback();
        let mut launch = LaunchState::new(callback);

        assert!(launch.take_callback(false).is_none());
        assert!(launch.take_callback(true).is_none());

        launch.set_surface_ready(true);
        assert!(launch.take_callback(false).is_none());

        let callback = launch
            .take_callback(true)
            .expect("launch callback should become available once surface and platform are ready");
        callback();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(
            launch.take_callback(true).is_none(),
            "launch callback must only fire once"
        );
    }

    #[test]
    fn handles_platform_ready_before_surface_and_surface_loss() {
        let (calls, callback) = counter_callback();
        let mut launch = LaunchState::new(callback);

        launch.set_surface_ready(true);
        assert!(launch.take_callback(false).is_none());

        launch.set_surface_ready(false);
        assert!(launch.take_callback(true).is_none());

        launch.set_surface_ready(true);
        let callback = launch
            .take_callback(true)
            .expect("launch callback should fire once surface recovers while platform is ready");
        callback();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cancel_prevents_launch_callback_from_firing() {
        let (calls, callback) = counter_callback();
        let mut launch = LaunchState::new(callback);

        launch.set_surface_ready(true);
        launch.cancel();
        assert!(launch.take_callback(true).is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }
}
