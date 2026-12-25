//! The View trait every widget implements, and Fill

use crate::dom::{WidgetKey, WidgetMeta};
use crate::style::Style;

use super::render_context::{RenderContext, StyledSubtree};

/// The axes along which a view takes whatever space it is offered - see
/// [`View::fills`].
///
/// ```
/// use revue::widget::Fill;
///
/// assert!(Fill::WIDTH.width && !Fill::WIDTH.height);
/// assert_eq!(Fill::new(true, true), Fill::BOTH);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Fill {
    /// Takes all the width it is offered
    pub width: bool,
    /// Takes all the height it is offered
    pub height: bool,
}

impl Fill {
    /// Fills neither axis: the view is the size it measures
    pub const NONE: Self = Self::new(false, false);
    /// Fills the width it is offered (a text field, a progress bar)
    pub const WIDTH: Self = Self::new(true, false);
    /// Fills the height it is offered (a vertical divider)
    pub const HEIGHT: Self = Self::new(false, true);
    /// Fills both axes
    pub const BOTH: Self = Self::new(true, true);

    /// Fill `width`, `height`, or both
    pub const fn new(width: bool, height: bool) -> Self {
        Self { width, height }
    }

    /// Fills each axis that either fills
    pub const fn or(self, other: Self) -> Self {
        Self::new(self.width || other.width, self.height || other.height)
    }
}

/// The core trait for all renderable components
///
/// Every widget in Revue implements the `View` trait, which provides:
/// - Rendering via [`render()`][Self::render]
/// - CSS selector support via [`id()`][Self::id], [`classes()`][Self::classes], and [`widget_type()`][Self::widget_type]
/// - Child exposure for container widgets via [`children()`][Self::children]
/// - Metadata generation via [`meta()`][Self::meta]
///
/// # Implementing View
///
/// At minimum, you only need to implement `render`:
///
/// ```
/// use revue::prelude::*;
///
/// struct MyWidget {
///     text: String,
/// }
///
/// impl View for MyWidget {
///     fn render(&self, ctx: &mut RenderContext) {
///         ctx.draw_text(0, 0, &self.text, Color::WHITE);
///     }
/// }
///
/// let mut buffer = revue::render::Buffer::new(4, 1);
/// let w = MyWidget { text: "Hi".into() };
/// w.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 4, 1)));
/// assert_eq!(buffer.get(1, 0).map(|c| c.symbol), Some('i'));
/// ```
///
/// # CSS Selector Support
///
/// Widgets can be styled via CSS using three selector types:
///
/// 1. **Type selector** - All widgets of a given type
///    ```css
///    MyWidget { color: red; }
///    ```
///
/// 2. **ID selector** - A specific widget (unique identifier)
///    ```
///    # use revue::prelude::*;
///    let widget = Text::new("Save").element_id("my-special-widget");
///    # assert_eq!(widget.id(), Some("my-special-widget"));
///    ```
///    ```css
///    #my-special-widget { color: blue; }
///    ```
///
/// 3. **Class selector** - Widgets with a specific class
///    ```
///    # use revue::prelude::*;
///    let widget = Text::new("Save").class("primary").class("active");
///    # assert_eq!(View::classes(&widget), ["primary", "active"]);
///    ```
///    ```css
///    .primary { color: green; }
///    .active { font-weight: bold; }
///    ```
///
/// # Container Widgets
///
/// Container widgets draw their children with
/// [`RenderContext::render_child`], which puts them in the DOM. A container
/// that also keeps them boxed (as `Stack` does) can expose them through
/// [`children()`][Self::children]:
///
/// ```
/// # use revue::prelude::*;
/// # struct MyContainer { children: Vec<Box<dyn View>> }
/// impl View for MyContainer {
///     fn children(&self) -> &[Box<dyn View>] {
///         &self.children
///     }
///     // ...
/// #   fn render(&self, _ctx: &mut RenderContext) {}
/// }
/// # let c = MyContainer { children: vec![Box::new(Text::new("a"))] };
/// # assert_eq!(c.children().len(), 1);
/// ```
///
/// # View Trait Object
///
/// `View` can be used as a trait object (`Box<dyn View>`) for dynamic polymorphism:
///
/// ```
/// # use revue::prelude::*;
/// fn render_any_widget(widget: Box<dyn View>, ctx: &mut RenderContext) {
///     widget.render(ctx);
/// }
/// # let mut buffer = revue::render::Buffer::new(2, 1);
/// # let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, 2, 1));
/// # render_any_widget(Box::new(Text::new("ok")), &mut ctx);
/// # assert_eq!(buffer.get(0, 0).map(|c| c.symbol), Some('o'));
/// ```
pub trait View {
    /// Render the view to the given context
    ///
    /// The `RenderContext` provides drawing primitives like:
    /// - `draw_text()` - Render text at a position
    /// - `fill()` - Fill a region with a character/color
    /// - `draw_border()` - Draw borders
    /// - `clear()` - Clear a region
    ///
    /// # Example
    ///
    /// ```
    /// # use revue::prelude::*;
    /// # struct W { label: String }
    /// # impl View for W {
    /// fn render(&self, ctx: &mut RenderContext) {
    ///     let area = ctx.area;
    ///     ctx.clear(0, 0, area.width, area.height);
    ///     ctx.draw_text(0, 0, &self.label, Color::WHITE);
    /// }
    /// # }
    /// # let mut buffer = revue::render::Buffer::new(3, 1);
    /// # W { label: "abc".into() }.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 3, 1)));
    /// # assert_eq!(buffer.get(2, 0).map(|c| c.symbol), Some('c'));
    /// ```
    fn render(&self, ctx: &mut RenderContext);

    /// The size this view wants, given at most `max_width` x `max_height`.
    ///
    /// `None` - the default - means "I fill whatever I am given". A view whose
    /// size follows from its content answers with it, so a container that
    /// sizes children to their content (`Stack::content_sized`) can give it
    /// exactly that.
    ///
    /// Answer with what the view would *paint*, clamped to the maximum: a
    /// one-line `Text` is one row tall and as wide as its text.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let _ = (max_width, max_height);
        None
    }

    /// [`measure`](Self::measure), with this frame's computed styles for the
    /// view's own subtree in hand.
    ///
    /// A crate-internal hook: a content-sized stack calls it for a child it is
    /// about to lay out under `css_layout`, so that CSS spacing *inside* the
    /// child - a nested stack's `gap`, its children's margins - is part of
    /// the size the child gets. `measure` alone cannot see the stylesheet.
    ///
    /// The default cannot account for that spacing, so it does not guess: when
    /// any descendant's style adds space, the view fills (`None`) rather than
    /// be handed a slot its content is clipped to. Otherwise it is `measure`.
    /// `Stack` answers exactly instead.
    #[doc(hidden)]
    fn measure_styled(
        &self,
        max_width: u16,
        max_height: u16,
        subtree: StyledSubtree<'_>,
    ) -> Option<(u16, u16)> {
        if subtree.descendants_add_space() {
            None
        } else {
            self.measure(max_width, max_height)
        }
    }

    /// The least space this view asks for while it fills: a `min-height` in
    /// the CSS sense. A content-sized stack shrinks its measured children to
    /// give a filling child this much on its main axis, and the child still
    /// takes more when there is more. It never pushes a sibling off for it, so
    /// with too little room the child gets less. `(0, 0)`, the default, asks
    /// for nothing.
    ///
    /// A crate-internal hook, like [`measure_styled`](Self::measure_styled):
    /// the 4.0 layout engine replaces it.
    #[doc(hidden)]
    fn min_size(&self) -> (u16, u16) {
        (0, 0)
    }

    /// The least space this view draws itself in, whatever it is given: its own
    /// `min_width` / `min_height`, which `render` puts back. Unlike
    /// [`min_size`](Self::min_size) this does not give way when there is too
    /// little room, or the next sibling would start inside the view: a
    /// content-sized stack holds it like a fixed size. `(0, 0)`, the default,
    /// holds nothing.
    ///
    /// A crate-internal hook, like `min_size`: the 4.0 layout engine replaces it.
    #[doc(hidden)]
    fn held_size(&self) -> (u16, u16) {
        (0, 0)
    }

    /// The axes along which this view takes whatever space it is offered;
    /// [`measure`](Self::measure) still gives its natural size on the other
    /// axis.
    ///
    /// A text field is one row tall but as wide as it is given: it answers
    /// [`Fill::WIDTH`], and `measure` answers one row. A content-sized stack
    /// (`Stack::content_sized`) treats a child that fills its main axis like
    /// one that does not measure (it shares what the measured children leave)
    /// and sizes it by `measure` otherwise. The default, [`Fill::NONE`],
    /// leaves `measure` in charge of both axes.
    fn fills(&self) -> Fill {
        Fill::NONE
    }

    /// Get widget type name (for CSS type selectors)
    ///
    /// The default implementation extracts the type name from the Rust type,
    /// without its path or generic arguments. For example, `MyApp::MyWidget`
    /// and `MyApp::MyWidget<'_, String>` both become `"MyWidget"`.
    ///
    /// A widget whose [`meta`](Self::meta) names another type (as
    /// `impl_view_meta!` does) overrides this with the same name.
    ///
    /// Override this if you want a custom type name for CSS matching:
    ///
    /// ```
    /// # use revue::prelude::*;
    /// # struct PrimaryButton;
    /// # impl View for PrimaryButton {
    /// #   fn render(&self, _ctx: &mut RenderContext) {}
    /// fn widget_type(&self) -> &'static str {
    ///     "button"  // Always match as "button" regardless of Rust type
    /// }
    /// # }
    /// # assert_eq!(PrimaryButton.widget_type(), "button");
    /// ```
    fn widget_type(&self) -> &'static str {
        // The path is cut after the generics are, so a path inside them
        // (`List<alloc::string::String>`) is not taken for the type's (#1638)
        let name = std::any::type_name::<Self>();
        let without_generics = name.split('<').next().unwrap_or(name);
        without_generics.rsplit("::").next().unwrap_or("Unknown")
    }

    /// Get element ID (for CSS #id selectors)
    ///
    /// Returns `None` by default. Override to provide a unique ID:
    ///
    /// ```
    /// # use revue::prelude::*;
    /// struct MyWidget {
    ///     id: Option<String>,
    /// }
    ///
    /// impl View for MyWidget {
    ///     fn id(&self) -> Option<&str> {
    ///         self.id.as_deref()
    ///     }
    /// #   fn render(&self, _ctx: &mut RenderContext) {}
    /// }
    /// # assert_eq!(MyWidget { id: Some("main".into()) }.id(), Some("main"));
    /// ```
    fn id(&self) -> Option<&str> {
        None
    }

    /// Get CSS classes (for CSS .class selectors)
    ///
    /// Returns an empty slice by default. Override to provide classes:
    ///
    /// ```
    /// # use revue::prelude::*;
    /// struct MyWidget {
    ///     classes: Vec<String>,
    /// }
    ///
    /// impl View for MyWidget {
    ///     fn classes(&self) -> &[String] {
    ///         &self.classes
    ///     }
    /// #   fn render(&self, _ctx: &mut RenderContext) {}
    /// }
    /// # assert_eq!(MyWidget { classes: vec!["primary".into()] }.classes(), ["primary"]);
    /// ```
    fn classes(&self) -> &[String] {
        &[]
    }

    /// Get child views (for container widgets)
    ///
    /// The DOM is built from this only with
    /// [`dom_from_render`](crate::core::app::AppBuilder::dom_from_render) off.
    /// By default it is built from the render traversal
    /// ([`RenderContext::render_child`]). `Stack` is the one built-in container
    /// that overrides this.
    ///
    /// The returned slice should contain **boxed trait objects** to enable
    /// heterogeneous child collections.
    ///
    /// # Example
    ///
    /// ```
    /// # use revue::prelude::*;
    /// struct MyContainer {
    ///     children: Vec<Box<dyn View>>,
    /// }
    ///
    /// impl View for MyContainer {
    ///     fn children(&self) -> &[Box<dyn View>] {
    ///         &self.children
    ///     }
    /// #   fn render(&self, _ctx: &mut RenderContext) {}
    /// }
    /// # let c = MyContainer { children: vec![Box::new(Text::new("a")), Box::new(Text::new("b"))] };
    /// # assert_eq!(c.children().len(), 2);
    /// ```
    fn children(&self) -> &[Box<dyn View>] {
        &[]
    }

    /// Check if this widget needs re-rendering
    ///
    /// Returns `true` by default. When it returns `false`, [`Stack`],
    /// `Layers`, `SplitView` and `TabView` do not draw this child in that
    /// frame. Other containers do not read it.
    ///
    /// [`Stack`]: crate::widget::Stack
    ///
    /// **A skipped child is not kept.** The frame buffer is cleared every frame,
    /// so what the child drew last frame is gone and its area stays blank. Use
    /// this to leave a widget out of a frame, not to cache its output: a widget
    /// on screen has to return `true` even when nothing about it changed.
    ///
    /// # Example
    ///
    /// ```
    /// # use revue::prelude::*;
    /// struct Panel {
    ///     shown: bool,
    ///     content: String,
    /// }
    ///
    /// impl View for Panel {
    ///     fn needs_render(&self) -> bool {
    ///         self.shown
    ///     }
    ///     fn render(&self, ctx: &mut RenderContext) {
    ///         // Not called when needs_render() returns false, and the area is blank
    ///         ctx.draw_text(0, 0, &self.content, Color::WHITE);
    ///     }
    /// }
    ///
    /// let ui = vstack()
    ///     .child(Panel { shown: false, content: "hidden".into() })
    ///     .child(Panel { shown: true, content: "shown".into() });
    /// let mut buffer = revue::render::Buffer::new(6, 2);
    /// ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 6, 2)));
    /// assert_eq!(buffer.get(0, 0).map(|c| c.symbol), Some(' '));
    /// assert_eq!(buffer.get(0, 1).map(|c| c.symbol), Some('s'));
    /// ```
    fn needs_render(&self) -> bool {
        true
    }

    /// Reconciliation key - this widget's identity across frames
    ///
    /// Returns `None` by default, which means identity is positional: the
    /// widget is reconciled against whatever node sat at the same index last
    /// frame. That is correct for a fixed layout and wrong for a dynamic
    /// collection - insert a row at the top of a list and every row below it
    /// matches the wrong node, so focus, selection and scroll offset all shift
    /// by one.
    ///
    /// Give the key the identity of the *data*, never the loop index.
    ///
    /// # Example
    ///
    /// ```
    /// # use revue::prelude::*;
    /// use revue::dom::WidgetKey;
    ///
    /// struct Todo {
    ///     id: u64,
    ///     title: String,
    /// }
    ///
    /// struct TodoRow {
    ///     todo: Todo,
    /// }
    ///
    /// impl View for TodoRow {
    ///     fn key(&self) -> Option<WidgetKey> {
    ///         Some(WidgetKey::from(self.todo.id))
    ///     }
    /// #   fn render(&self, _ctx: &mut RenderContext) {}
    /// }
    ///
    /// let row = TodoRow { todo: Todo { id: 7, title: "Write docs".into() } };
    /// assert_eq!(row.key(), Some(WidgetKey::from(7u64)));
    /// ```
    fn key(&self) -> Option<WidgetKey> {
        None
    }

    /// Inline style - the widget's own style, applied after every stylesheet
    /// rule, as an HTML `style` attribute is.
    ///
    /// Returns `None` by default. Widgets that keep a
    /// [`WidgetProps`](crate::widget::WidgetProps) and use
    /// [`impl_view_meta!`](crate::impl_view_meta) return what
    /// [`WidgetProps::style`](crate::widget::WidgetProps::style) set. The
    /// renderer copies it onto the widget's DOM node each frame.
    ///
    /// The cascade copies only the fields that differ from
    /// [`Style::default`], so a field set to its default value does not
    /// override a stylesheet rule (#1139, fixed in 4.0).
    fn inline_style(&self) -> Option<Style> {
        None
    }

    /// Get widget metadata for DOM
    ///
    /// This method combines `widget_type()`, `id()`, `classes()` and `key()`
    /// into a `WidgetMeta` struct used by the DOM builder. You typically don't
    /// need to override this.
    fn meta(&self) -> WidgetMeta {
        let mut meta = WidgetMeta::new(self.widget_type());
        if let Some(id) = self.id() {
            meta.id = Some(id.to_string());
        }
        for class in self.classes() {
            meta.classes.insert(class.clone());
        }
        meta.key = self.key();
        meta
    }
}

/// Implement View for `Box<dyn View>` to allow boxed views to be used as children
impl View for Box<dyn View> {
    fn render(&self, ctx: &mut RenderContext) {
        (**self).render(ctx);
    }

    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        (**self).measure(max_width, max_height)
    }

    fn measure_styled(
        &self,
        max_width: u16,
        max_height: u16,
        subtree: StyledSubtree<'_>,
    ) -> Option<(u16, u16)> {
        (**self).measure_styled(max_width, max_height, subtree)
    }

    fn fills(&self) -> Fill {
        (**self).fills()
    }

    fn min_size(&self) -> (u16, u16) {
        (**self).min_size()
    }

    fn held_size(&self) -> (u16, u16) {
        (**self).held_size()
    }

    fn widget_type(&self) -> &'static str {
        (**self).widget_type()
    }

    fn id(&self) -> Option<&str> {
        (**self).id()
    }

    fn classes(&self) -> &[String] {
        (**self).classes()
    }

    fn children(&self) -> &[Box<dyn View>] {
        (**self).children()
    }

    fn needs_render(&self) -> bool {
        (**self).needs_render()
    }

    fn key(&self) -> Option<WidgetKey> {
        (**self).key()
    }

    fn inline_style(&self) -> Option<Style> {
        (**self).inline_style()
    }

    fn meta(&self) -> WidgetMeta {
        (**self).meta()
    }
}

/// A borrowed view is a view, so a container can render a widget it does
/// not own - one held in a field, or passed down from its caller.
impl<V: View + ?Sized> View for &V {
    fn render(&self, ctx: &mut RenderContext) {
        (**self).render(ctx);
    }

    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        (**self).measure(max_width, max_height)
    }

    fn measure_styled(
        &self,
        max_width: u16,
        max_height: u16,
        subtree: StyledSubtree<'_>,
    ) -> Option<(u16, u16)> {
        (**self).measure_styled(max_width, max_height, subtree)
    }

    fn fills(&self) -> Fill {
        (**self).fills()
    }

    fn min_size(&self) -> (u16, u16) {
        (**self).min_size()
    }

    fn held_size(&self) -> (u16, u16) {
        (**self).held_size()
    }

    fn widget_type(&self) -> &'static str {
        (**self).widget_type()
    }

    fn id(&self) -> Option<&str> {
        (**self).id()
    }

    fn classes(&self) -> &[String] {
        (**self).classes()
    }

    fn children(&self) -> &[Box<dyn View>] {
        (**self).children()
    }

    fn needs_render(&self) -> bool {
        (**self).needs_render()
    }

    fn key(&self) -> Option<WidgetKey> {
        (**self).key()
    }

    fn inline_style(&self) -> Option<Style> {
        (**self).inline_style()
    }

    fn meta(&self) -> WidgetMeta {
        (**self).meta()
    }
}
