// Only the `async` runner below names `Pilot`, and that runner is gated. The
// import has to carry the same gate or a `--no-default-features` build warns -
// which `-D warnings` makes an error, and CI never built that combination.
#[cfg(feature = "async")]
use super::core::Pilot;

/// Async test runner for Pilot
///
/// [`run_with`](Self::run_with) builds a [`TestApp`](crate::testing::TestApp)
/// for a view and hands a [`Pilot`] for it to an async
/// closure, whose future may use the pilot across `.await`s.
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
/// AsyncPilot::run_with(Text::new("hello"), async |mut pilot| {
///     pilot.wait_ms_async(10).await;
///     pilot.assert_contains("hello");
/// })
/// .await;
/// # });
/// # }
/// ```
pub struct AsyncPilot;

impl AsyncPilot {
    /// Create a test runner that will run the test asynchronously
    ///
    /// The future the closure returns cannot borrow the pilot (#1744), so it
    /// cannot call the pilot after an `.await`. Use [`AsyncPilot::run_with`].
    #[cfg(feature = "async")]
    #[deprecated(
        since = "3.20.0",
        note = "the future cannot borrow the pilot; use `AsyncPilot::run_with` with an async closure"
    )]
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

    /// Run an async closure with a pilot for `view`
    ///
    /// Builds a [`TestApp`](crate::testing::TestApp) for `view` and awaits the
    /// closure on a [`Pilot`] for it. The closure's future borrows the pilot,
    /// so it can use the pilot before and after each `.await`. It runs on the
    /// caller's runtime, such as a `#[tokio::test]`.
    #[cfg(feature = "async")]
    pub async fn run_with<V, F>(view: V, f: F)
    where
        V: crate::widget::View,
        F: for<'a> AsyncFnOnce(Pilot<'a, V>),
    {
        let mut app = crate::testing::TestApp::new(view);
        f(Pilot::new(&mut app)).await;
    }
}
