// Only the `async` runner below names `Pilot`, and that runner is gated. The
// import has to carry the same gate or a `--no-default-features` build warns -
// which `-D warnings` makes an error, and CI never built that combination.
#[cfg(feature = "async")]
use super::core::Pilot;

/// Async test runner for Pilot
///
/// Provides a more ergonomic way to run async tests.
///
/// The future that [`run`](Self::run)'s closure returns cannot borrow the
/// pilot yet, so checks that `.await` call [the pilot's `*_async` methods](crate::testing::Pilot)
/// on a pilot of their own:
///
/// # Example
///
/// ```rust
/// # #[cfg(feature = "async")]
/// # {
/// use revue::prelude::*;
/// use revue::testing::*;
///
/// # tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
/// // In a `#[tokio::test] async fn test_async_pilot()`:
/// let mut app = TestApp::new(Text::new("hello"));
/// let mut pilot = Pilot::new(&mut app);
///
/// pilot.type_text("hello");
/// pilot.wait_ms_async(10).await;
/// pilot.assert_contains("hello");
/// # });
/// # }
/// ```
pub struct AsyncPilot;

impl AsyncPilot {
    /// Create a test runner that will run the test asynchronously
    #[cfg(feature = "async")]
    pub async fn run<V, F, Fut>(view: V, f: F)
    where
        V: crate::widget::View,
        F: FnOnce(Pilot<'_, V>) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        let mut app = crate::testing::TestApp::new(view);
        let pilot = Pilot::new(&mut app);
        f(pilot).await;
    }
}
