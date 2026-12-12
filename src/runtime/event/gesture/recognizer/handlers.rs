//! Who hears a gesture: registering, clearing and calling the handlers

use super::GestureRecognizer;
use crate::event::gesture::types::*;
use std::sync::Arc;

/// A handler for one kind of gesture, as the `*Callback` types spell it.
type Handler<T> = Arc<dyn Fn(&T) + Send + Sync>;

impl GestureRecognizer {
    /// Register a swipe handler
    pub fn on_swipe<F>(&mut self, handler: F)
    where
        F: Fn(&SwipeGesture) + Send + Sync + 'static,
    {
        self.swipe_handlers.push(Arc::new(handler));
    }

    /// Register a long press handler
    pub fn on_long_press<F>(&mut self, handler: F)
    where
        F: Fn(&LongPressGesture) + Send + Sync + 'static,
    {
        self.long_press_handlers.push(Arc::new(handler));
    }

    /// Register a drag handler
    pub fn on_drag<F>(&mut self, handler: F)
    where
        F: Fn(&DragGesture) + Send + Sync + 'static,
    {
        self.drag_handlers.push(Arc::new(handler));
    }

    /// Register a pinch handler
    pub fn on_pinch<F>(&mut self, handler: F)
    where
        F: Fn(&PinchGesture) + Send + Sync + 'static,
    {
        self.pinch_handlers.push(Arc::new(handler));
    }

    /// Register a tap handler
    pub fn on_tap<F>(&mut self, handler: F)
    where
        F: Fn(&TapGesture) + Send + Sync + 'static,
    {
        self.tap_handlers.push(Arc::new(handler));
    }

    /// Register a double-tap handler
    pub fn on_double_tap<F>(&mut self, handler: F)
    where
        F: Fn(&TapGesture) + Send + Sync + 'static,
    {
        self.double_tap_handlers.push(Arc::new(handler));
    }

    /// Register a generic gesture handler
    pub fn on_gesture<F>(&mut self, handler: F)
    where
        F: Fn(&Gesture) + Send + Sync + 'static,
    {
        self.gesture_handlers.push(Arc::new(handler));
    }

    /// Clear all handlers
    pub fn clear_handlers(&mut self) {
        self.swipe_handlers.clear();
        self.long_press_handlers.clear();
        self.drag_handlers.clear();
        self.pinch_handlers.clear();
        self.tap_handlers.clear();
        self.double_tap_handlers.clear();
        self.gesture_handlers.clear();
    }

    /// Call the handlers for this kind of gesture, then the general ones,
    /// and give back the gesture as a [`Gesture`].
    pub(super) fn emit<T: Clone>(
        &self,
        handlers: &[Handler<T>],
        gesture: T,
        wrap: fn(T) -> Gesture,
    ) -> Gesture {
        for handler in handlers {
            handler(&gesture);
        }
        let gesture = wrap(gesture);
        for handler in &self.gesture_handlers {
            handler(&gesture);
        }
        gesture
    }
}
