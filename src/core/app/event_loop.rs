//! The event loop: running the app, dispatching events and hot reload

#[cfg(feature = "hot-reload")]
use super::HotReloadEvent;
use super::{is_quit_key, is_tab_key, signals, App};
use crate::constants::FRAME_DURATION_60FPS;
use crate::event::{Event, EventSource, Key, KeyEvent, MouseButton, MouseEventKind, TickSchedule};
use crate::render::Terminal;
use crate::widget::View;
use std::io::{stdout, Write};

impl App {
    /// Run the application with a root view and event handler
    ///
    /// # Arguments
    ///
    /// * `view` - The root view component to render
    /// * `handler` - Callback for handling events, returns whether to redraw
    ///
    /// # Default actions
    ///
    /// After the handler returns, Ctrl+C quits, and with
    /// [`tab_navigation`](crate::core::app::AppBuilder::tab_navigation) Tab and
    /// Shift+Tab move focus. A handler that used the key itself calls
    /// [`prevent_default`](Self::prevent_default) to skip that for the event.
    ///
    /// # Headless
    ///
    /// Inside [`HeadlessRun::capture`](crate::testing::HeadlessRun::capture)
    /// on this thread, `run` leaves the process terminal alone: it draws into
    /// a buffer, takes the scripted events and returns when the app quits or
    /// the script ends.
    ///
    /// # Shutdown
    ///
    /// `run` returns `Ok(())` after [`quit`](Self::quit), after plugins have
    /// unmounted and the terminal has been restored. On unix, `SIGTERM`,
    /// `SIGHUP` and `SIGINT` take the same path while `run` is running; a
    /// second signal during that shutdown kills the process. Ctrl+C is not a
    /// signal here - in raw mode it arrives as a key event. Windows has no
    /// equivalent: Ctrl+Break or closing the console ends the process without
    /// unmounting plugins.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Terminal initialization fails (e.g., not a TTY)
    /// - Mouse capture initialization fails
    /// - Drawing to terminal fails
    /// - Event reading fails (e.g., terminal disconnected)
    /// - Terminal restoration fails
    /// - Hot-reload CSS parsing fails (when `hot-reload` feature is enabled)
    ///
    /// # Example
    ///
    /// ```rust
    /// use revue::prelude::*;
    /// # use revue::testing::HeadlessRun;
    ///
    /// # let run = HeadlessRun::new(20, 1).keys([Key::Char('q')]).capture(|| {
    /// let mut app = App::builder().build();
    /// app.run(Text::new("Press q"), |event, _view, app| {
    ///     match event {
    ///         Event::Key(key) if key.key == Key::Char('q') => app.quit(),
    ///         _ => {}
    ///     }
    ///     false
    /// })
    /// # });
    /// # assert!(run.output.is_ok());
    /// # assert!(run.quit_by_app);
    /// ```
    pub fn run<V, H>(&mut self, mut view: V, mut handler: H) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
    {
        use crate::event::EventReader;

        if let Some(script) = crate::testing::headless::installed() {
            return self.run_headless(view, handler, script);
        }

        // From here on `kill`, a closed terminal window or `kill -INT` ends the
        // loop like `quit()` does, so plugins unmount and the terminal is
        // restored. In raw mode Ctrl+C is a key event and never reaches this.
        // Listening starts before the terminal changes mode, so there is no
        // window in which a signal kills the process mid-TUI.
        let signals = signals::ShutdownSignals::listen();

        let mut terminal = Terminal::new(stdout())?;
        terminal.init_with_mouse(self.mouse_capture)?;

        // Update plugin context with terminal size
        let (width, height) = terminal.size();
        self.plugins.update_terminal_size(width, height);

        // Mount plugins
        if let Err(e) = self.plugins.mount() {
            crate::log_warn!("Plugin mount failed: {}", e);
        }

        let reader = EventReader::new(FRAME_DURATION_60FPS);
        self.run_loop(&mut view, &mut terminal, &mut handler, || {
            if signals.requested() {
                return Ok(None);
            }
            reader.read().map(Some)
        })?;

        terminal.restore()?;
        Ok(())
    }

    /// Run the application on a terminal and an event source the caller owns,
    /// such as one session of a program that serves many over SSH
    ///
    /// Nothing process-wide is touched: no raw mode, no panic hook, no signal
    /// handlers, and the terminal is not restored at the end. `terminal` keeps
    /// its size until an [`Event::Resize`] from `events` changes it, and the
    /// bytes drawn go to its writer, which the caller drains or bounds.
    ///
    /// The loop ends when the app quits or `events` closes.
    ///
    /// # Errors
    ///
    /// Returns an error if drawing or reading an event fails.
    ///
    /// # Example
    ///
    /// ```
    /// use revue::core::app::App;
    /// use revue::event::Event;
    /// use revue::render::Terminal;
    /// use revue::widget::Text;
    ///
    /// let (input, events) = std::sync::mpsc::channel::<Event>();
    /// drop(input); // the session is over: the loop ends
    ///
    /// let mut terminal = Terminal::with_size(Vec::new(), 20, 3);
    /// App::builder()
    ///     .build()
    ///     .run_on(Text::new("hello"), &mut terminal, events, |_, _, _| false)
    ///     .unwrap();
    /// assert!(!terminal.writer().is_empty());
    /// ```
    pub fn run_on<V, H, W, S>(
        &mut self,
        mut view: V,
        terminal: &mut Terminal<W>,
        mut events: S,
        mut handler: H,
    ) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
        W: Write,
        S: EventSource,
    {
        let (width, height) = terminal.size();
        self.buffers[0].resize(width, height);
        self.buffers[1].resize(width, height);
        self.plugins.update_terminal_size(width, height);

        if let Err(e) = self.plugins.mount() {
            crate::log_warn!("Plugin mount failed: {}", e);
        }

        let mut schedule = TickSchedule::new(FRAME_DURATION_60FPS);
        self.run_loop(&mut view, terminal, &mut handler, || {
            schedule.next_event(&mut events)
        })
    }

    /// [`run`](Self::run) inside a [`HeadlessRun`](crate::testing::HeadlessRun):
    /// a buffer of the given size, the scripted events and nothing else, then
    /// the frames go back to the run
    fn run_headless<V, H>(
        &mut self,
        mut view: V,
        mut handler: H,
        mut script: crate::testing::headless::Script,
    ) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
    {
        let (width, height) = (script.width, script.height);
        let mut terminal = Terminal::with_size(std::io::sink(), width, height);
        self.buffers[0].resize(width, height);
        self.buffers[1].resize(width, height);
        self.plugins.update_terminal_size(width, height);

        if let Err(e) = self.plugins.mount() {
            crate::log_warn!("Plugin mount failed: {}", e);
        }

        self.start_loop(&view, &mut terminal)?;
        let first = self.presented_buffer().clone();
        let result = self.loop_events(&mut view, &mut terminal, &mut handler, || {
            Ok(script.next_event())
        });
        crate::testing::headless::record(&first, self.presented_buffer(), &script);
        result
    }

    /// Draw, then handle events and draw again until the app quits or
    /// `next_event` has no more. Unmounts plugins at the end.
    fn run_loop<V, H, W>(
        &mut self,
        view: &mut V,
        terminal: &mut Terminal<W>,
        handler: &mut H,
        next_event: impl FnMut() -> crate::Result<Option<Event>>,
    ) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
        W: Write,
    {
        self.start_loop(&*view, terminal)?;
        self.loop_events(view, terminal, handler, next_event)
    }

    /// The first frame of [`run_loop`](Self::run_loop)
    fn start_loop<V: View, W: Write>(
        &mut self,
        view: &V,
        terminal: &mut Terminal<W>,
    ) -> crate::Result<()> {
        self.running = true;
        self.last_tick = crate::utils::clock::now();

        self.apply_late_plugin_styles();
        self.dom.build(view);
        self.draw(view, terminal, true)
    }

    /// The rest of [`run_loop`](Self::run_loop), after the first frame
    fn loop_events<V, H, W>(
        &mut self,
        view: &mut V,
        terminal: &mut Terminal<W>,
        handler: &mut H,
        mut next_event: impl FnMut() -> crate::Result<Option<Event>>,
    ) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
        W: Write,
    {
        while self.running {
            // Check for hot reload events
            #[cfg(feature = "hot-reload")]
            {
                if let Some(should_reload) = self.check_hot_reload() {
                    if should_reload {
                        self.needs_force_redraw = true;
                        self.draw(&*view, terminal, true)?;
                    }
                }
            }

            let Some(event) = next_event()? else {
                self.quit();
                break;
            };
            if let Event::Resize(width, height) = event {
                terminal.resize(width, height);
            }
            // Changes background threads made to signals reach the effects
            // and computed values tracked here (#873)
            crate::reactive::cross_thread::drain();
            let mut should_draw = self.handle_event(event, view, handler);
            // A plugin the handler registered brings its styles (#1395)
            should_draw |= self.apply_late_plugin_styles();

            if should_draw {
                self.draw(&*view, terminal, false)?;
            }
        }

        // Unmount plugins before exit
        if let Err(e) = self.plugins.unmount() {
            crate::log_warn!("Plugin unmount failed: {}", e);
        }
        Ok(())
    }

    /// Run the application with a simplified key event handler
    ///
    /// This is a convenience method that wraps `run` with a simpler handler signature
    /// that only receives `KeyEvent` instead of all `Event` types.
    ///
    /// The handler has no access to the app, so it cannot quit it: returning
    /// `false` only skips the redraw, and only Ctrl+C (or a termination
    /// signal) ends the loop. For a quit key such as `q`, use [`App::run`]
    /// and call [`App::quit`] from its handler.
    ///
    /// # Arguments
    ///
    /// * `view` - The root view component
    /// * `handler` - A function that handles key events and returns whether to redraw
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Terminal initialization fails (e.g., not a TTY)
    /// - Mouse capture initialization fails
    /// - Drawing to terminal fails
    /// - Event reading fails (e.g., terminal disconnected)
    /// - Terminal restoration fails
    /// - Hot-reload CSS parsing fails (when `hot-reload` feature is enabled)
    ///
    /// # Example
    ///
    /// ```rust
    /// use revue::prelude::*;
    /// # use revue::testing::HeadlessRun;
    ///
    /// struct Counter(i32);
    ///
    /// impl Counter {
    ///     fn handle_key(&mut self, key: &Key) -> bool {
    ///         if *key == Key::Up {
    ///             self.0 += 1;
    ///             return true;
    ///         }
    ///         false
    ///     }
    /// }
    ///
    /// impl View for Counter {
    ///     fn render(&self, ctx: &mut RenderContext) {
    ///         Text::new(format!("{}", self.0)).render(ctx);
    ///     }
    /// }
    ///
    /// # let run = HeadlessRun::new(10, 1).keys([Key::Up, Key::Up]).capture(|| {
    /// let mut app = App::builder().build();
    /// app.run_with_handler(Counter(0), |key_event, view| {
    ///     view.handle_key(&key_event.key)
    /// })
    /// # });
    /// # assert!(run.output.is_ok());
    /// # assert_eq!(run.last_text(), "2");
    /// ```
    pub fn run_with_handler<V, H>(&mut self, view: V, mut handler: H) -> crate::Result<()>
    where
        V: View,
        H: FnMut(&KeyEvent, &mut V) -> bool,
    {
        self.run(view, move |event, view, _app| match event {
            Event::Key(key_event) => handler(key_event, view),
            _ => false,
        })
    }

    /// Handle a single event
    pub(super) fn handle_event<V, H>(&mut self, event: Event, view: &mut V, handler: &mut H) -> bool
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
    {
        self.default_prevented = false;
        let mut should_draw = handler(&event, view, self);
        let prevented = std::mem::take(&mut self.default_prevented);

        match event {
            Event::Key(key) if !prevented && is_quit_key(&key) => {
                self.quit();
                return false;
            }
            Event::Resize(w, h) => {
                self.buffers[0].resize(w, h);
                self.buffers[1].resize(w, h);
                self.plugins.update_terminal_size(w, h);
                self.needs_force_redraw = true;
                self.needs_layout_rebuild = true; // Resize requires full layout rebuild
                should_draw = true;
            }
            Event::Key(key) if !prevented && self.tab_navigation && is_tab_key(&key) => {
                should_draw |= self.track_tab_focus(&key);
            }
            Event::Mouse(ref mouse) => {
                if self.track_hover(mouse.x, mouse.y) {
                    should_draw = true;
                }
                if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left))
                    && self.track_click_focus(mouse.x, mouse.y)
                {
                    should_draw = true;
                }
            }
            Event::Tick => {
                let now = crate::utils::clock::now();
                let delta = now.duration_since(self.last_tick);
                self.last_tick = now;
                // Update both legacy and node-aware transitions
                self.transitions.update(delta);
                self.transitions.update_nodes(delta);
                // Tick plugins
                if let Err(e) = self.plugins.tick(delta) {
                    crate::log_warn!("Plugin tick failed: {}", e);
                }
                if self.transitions.has_active() {
                    should_draw = true;
                }
            }
            _ => {}
        }

        should_draw || self.needs_force_redraw
    }

    /// Drain pending hot reload events and, if a stylesheet file changed,
    /// rebuild the stylesheet. Returns `Some(true)` when a redraw is needed,
    /// `None` when hot reload is off.
    #[cfg(feature = "hot-reload")]
    fn check_hot_reload(&mut self) -> Option<bool> {
        let hr = self.hot_reload.as_mut()?;

        let mut touched = false;
        while let Some(event) = hr.poll() {
            match event {
                // Which path an event names depends on the platform and on how
                // the editor saved (in place, or via a temp file and a rename),
                // so any change in a watched directory re-reads the files;
                // `reload_styles` ignores files whose text did not change.
                HotReloadEvent::StylesheetChanged(path) | HotReloadEvent::FileCreated(path) => {
                    crate::log_debug!("Hot reload: {:?} changed", path);
                    touched = true;
                }
                HotReloadEvent::FileDeleted(path) => {
                    crate::log_debug!("Hot reload: {:?} deleted", path);
                }
                HotReloadEvent::Error(e) => {
                    crate::log_warn!("Hot reload error: {}", e);
                }
            }
        }

        Some(touched && self.reload_styles())
    }

    /// Re-read the stylesheet files and, if any changed, replace the
    /// stylesheet with one rebuilt from all sources. Returns whether it did.
    #[cfg(feature = "hot-reload")]
    pub(super) fn reload_styles(&mut self) -> bool {
        if !self.style_sources.reload_files() {
            return false;
        }
        self.dom.set_stylesheet(self.style_sources.stylesheet());
        self.needs_force_redraw = true;
        true
    }

    /// Add the styles of the plugins registered after the app was built to
    /// the stylesheet, and to the hot reload sources so a reload keeps them
    /// (#1395). Returns whether the stylesheet changed.
    pub(super) fn apply_late_plugin_styles(&mut self) -> bool {
        let Some(css) = self.plugins.take_pending_styles() else {
            return false;
        };
        let sheet = match crate::style::parse_css(&css) {
            Ok(sheet) => sheet,
            Err(e) => {
                crate::log_warn!("Plugin styles failed to parse: {}", e);
                return false;
            }
        };
        #[cfg(feature = "hot-reload")]
        self.style_sources.push_fixed(sheet.clone());
        self.dom.stylesheet_mut().merge(sheet);
        self.needs_force_redraw = true;
        true
    }

    /// Move `:hover` to whatever the pointer is over.
    ///
    /// Returns `true` if it moved, which is when the frame has to be redrawn.
    ///
    /// The map it queries is filled by the paint pass, so this is inert unless
    /// [`dom_from_render`](crate::dom::DomRenderer::dom_from_render) is on -
    /// without it no node below the root is ever associated with an area, and
    /// `:hover` never matched anything anyway.
    fn track_hover(&mut self, x: u16, y: u16) -> bool {
        if !self.dom.dom_from_render() {
            return false;
        }
        let target = self.dom.node_at(x, y);
        self.dom.set_hover_node(target)
    }

    /// Drive [`handle_event`](Self::handle_event) with a no-op user handler.
    ///
    /// The harness needs the real dispatch, not a reimplementation of it -
    /// otherwise a test can agree with itself while the event loop ignores the
    /// event entirely.
    pub(crate) fn dispatch_for_test<V: View>(&mut self, event: Event, view: &mut V) -> bool {
        let mut handler = |_: &Event, _: &mut V, _: &mut Self| false;
        self.handle_event(event, view, &mut handler)
    }

    /// [`dispatch_for_test`](Self::dispatch_for_test) with the app's own handler.
    pub(crate) fn dispatch_with_for_test<V, H>(
        &mut self,
        event: Event,
        view: &mut V,
        mut handler: H,
    ) -> bool
    where
        V: View,
        H: FnMut(&Event, &mut V, &mut Self) -> bool,
    {
        self.handle_event(event, view, &mut handler)
    }

    /// Move focus to whatever focusable thing was clicked.
    ///
    /// Returns `true` if focus moved. A click on nothing focusable - a label,
    /// a plain container - leaves focus where it was, rather than clearing it;
    /// that is what every other toolkit does and what users expect.
    ///
    /// This sets `NodeState.focused` and nothing else. Widgets still read their
    /// own `focused` field, so no widget *behavior* changes yet - what changes
    /// is that `:focus` rules finally match. Handing widgets the node's state
    /// is Phase 2-2.
    fn track_click_focus(&mut self, x: u16, y: u16) -> bool {
        if !self.dom.dom_from_render() {
            return false;
        }
        match self.dom.focus_target_at(x, y) {
            Some(target) => self.dom.set_focus_node(Some(target)),
            None => false,
        }
    }

    /// Move focus to the next or previous focusable node.
    ///
    /// Returns `true` if focus moved. Terminals send Shift+Tab as its own key
    /// (`BackTab`) rather than Tab with a shift flag, but some send the flag
    /// instead, so both are read as backwards.
    fn track_tab_focus(&mut self, key: &KeyEvent) -> bool {
        let backwards = key.key == Key::BackTab || key.shift;
        if backwards {
            self.dom.focus_prev()
        } else {
            self.dom.focus_next()
        }
    }

    /// [`track_hover`](Self::track_hover), for the pipeline harness.
    ///
    /// The harness drives the same code the event loop does; without this it
    /// would have to reimplement the hit test and could then agree with itself
    /// while disagreeing with production.
    pub(crate) fn track_hover_for_test(&mut self, x: u16, y: u16) -> bool {
        self.track_hover(x, y)
    }
}
