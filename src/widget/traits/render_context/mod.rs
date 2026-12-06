//! Render context for widget rendering

pub(crate) mod box_model;
mod css;
pub(crate) use css::border_or_text_color;
pub(crate) mod edit_line;
mod focus;
pub mod overlay;
mod progress;
mod relative;
mod segments;
mod shapes;
mod text;
mod types;

#[cfg(test)]
mod tests;

pub use overlay::{OverlayEntry, OverlayQueue};
pub(crate) use relative::caret_cells;
pub use types::ProgressBarConfig;

use super::View;
use crate::dom::{CollectSink, DomId, NodeState};
use crate::layout::Rect;
use crate::render::Buffer;
use crate::style::{Display, Style};

/// One node as the paint pass sees it.
pub struct PaintNode<'a> {
    pub id: DomId,
    pub style: Option<&'a Style>,
    pub(crate) state: Option<&'a NodeState>,
    /// Nodes in this node's subtree, itself included.
    ///
    /// The collect pass records pre-order, so a subtree is contiguous. That
    /// makes this both the distance to the next sibling and the amount to skip
    /// for a `display: none` node.
    pub(crate) subtree_len: usize,
}

/// A node and everything under it, as this frame's paint pass recorded them.
///
/// What a container hands [`View::measure_styled`]: the node's own computed
/// style, and its children's subtrees in the order it rendered them. It only
/// exists in a paint pass with [`css_layout`](RenderContext::css_layout) on,
/// so every subtree length in it is real.
///
/// The slice is bounded to the subtree, so a walk over a node that rendered
/// fewer children during collect than it holds simply runs out - it never
/// reads a sibling's node.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct StyledSubtree<'a> {
    /// `nodes[0]` is the node itself; the rest is its subtree, pre-order.
    nodes: &'a [PaintNode<'a>],
}

impl<'a> StyledSubtree<'a> {
    /// The subtree rooted at `nodes[idx]`, if there is such a node.
    fn at(nodes: &'a [PaintNode<'a>], idx: usize) -> Option<Self> {
        let node = nodes.get(idx)?;
        let end = idx.saturating_add(node.subtree_len.max(1)).min(nodes.len());
        Some(Self {
            nodes: &nodes[idx..end],
        })
    }

    /// The node's own computed style.
    pub(crate) fn style(&self) -> Option<&'a Style> {
        self.nodes.first().and_then(|n| n.style)
    }

    /// The subtrees of the node's children, in the order they were rendered.
    pub(crate) fn children(&self) -> impl Iterator<Item = StyledSubtree<'a>> {
        let nodes = self.nodes;
        let mut idx = 1;
        std::iter::from_fn(move || {
            let child = Self::at(nodes, idx)?;
            idx += child.nodes.len();
            Some(child)
        })
    }

    /// Does any descendant's style add space that a bare
    /// [`measure`](View::measure) cannot know about?
    ///
    /// That is a CSS box (margins, sizes, bounds), a positive `gap`, or
    /// `flex-wrap`. The node's own box is not counted: whoever lays the node
    /// out folds that in itself.
    pub(crate) fn descendants_add_space(&self) -> bool {
        self.nodes.iter().skip(1).filter_map(|n| n.style).any(|s| {
            box_model::specifies_anything(s)
                || s.layout.gap.is_some_and(|g| g > 0)
                || s.layout.flex_wrap != crate::style::FlexWrap::NoWrap
        })
    }
}

/// Which half of the frame this context belongs to.
///
/// A frame renders the view twice: once to discover the tree, once to paint it
/// with the styles that tree produced. See
/// [`dom::renderer::collect`](crate::dom::CollectSink).
///
/// `None` means neither - a context built directly rather than through
/// [`RenderContext::render_child`]. Those still render; they just do not
/// register a node, which is the pre-existing behavior.
pub enum RenderPass<'a> {
    /// Recording what each widget renders, in traversal order.
    Collect {
        sink: &'a mut CollectSink,
        /// Index of this widget in the sink; `None` at the root's parent.
        parent: Option<usize>,
    },
    /// Painting, with the nodes the collect pass produced.
    ///
    /// `next` is a shared cursor into `nodes`. The two traversals are the same
    /// walk, so a counter is enough to align them - and after each child it is
    /// reset to that child's subtree end, so a child that renders a different
    /// number of nodes than it did during collect cannot drag its siblings out
    /// of alignment.
    Paint {
        nodes: &'a [PaintNode<'a>],
        next: &'a mut usize,
        /// Apply each node's specified CSS box properties to the area its
        /// parent gave it. See [`AppBuilder::css_layout`](crate::core::app::AppBuilder::css_layout).
        css_layout: bool,
        /// Where each node ends up on screen, in paint order.
        ///
        /// Filled here because this is the only point that holds both a node's
        /// identity and the area it was actually painted into. A node that is
        /// entirely clipped away contributes nothing - it is not on screen, so
        /// it cannot be under the pointer.
        hits: &'a mut Vec<(DomId, Rect)>,
    },
}

/// Render context passed to widgets
pub struct RenderContext<'a> {
    /// Buffer to render into
    pub buffer: &'a mut Buffer,
    /// Available area for rendering
    pub area: Rect,
    /// Computed style from CSS cascade
    pub style: Option<&'a Style>,
    /// Current widget state
    pub state: Option<&'a NodeState>,
    /// Transition values for animations (property name -> current value)
    transitions: Option<&'a std::collections::HashMap<String, f32>>,
    /// Overlay queue for floating content (dropdowns, tooltips, toasts)
    overlays: Option<&'a mut OverlayQueue>,
    /// Clipping region for overflow: hidden (absolute coordinates)
    ///
    /// When set, all drawing operations are clipped to this rectangle.
    /// Content outside this area is not rendered.
    clip: Option<Rect>,
    /// Which half of the frame this context belongs to, if either.
    pub pass: Option<RenderPass<'a>>,
    /// The background this widget gave its whole box, if it did - see
    /// [`fill_box_background`](Self::fill_box_background).
    box_background: Option<crate::style::Color>,
    /// The widget paints the stylesheet's `background` into its own shape,
    /// see [`paint_background_to_shape`](Self::paint_background_to_shape).
    background_to_shape: bool,
}

impl<'a> RenderContext<'a> {
    /// Create a basic render context (without style/state)
    pub fn new(buffer: &'a mut Buffer, area: Rect) -> Self {
        Self {
            buffer,
            area,
            style: None,
            state: None,
            transitions: None,
            overlays: None,
            clip: None,
            pass: None,
            box_background: None,
            background_to_shape: false,
        }
    }

    /// Create a render context with style
    pub fn with_style(buffer: &'a mut Buffer, area: Rect, style: &'a Style) -> Self {
        Self {
            buffer,
            area,
            style: Some(style),
            state: None,
            transitions: None,
            overlays: None,
            clip: None,
            pass: None,
            box_background: None,
            background_to_shape: false,
        }
    }

    /// Create a full render context
    pub fn full(
        buffer: &'a mut Buffer,
        area: Rect,
        style: &'a Style,
        state: &'a NodeState,
    ) -> Self {
        Self {
            buffer,
            area,
            style: Some(style),
            state: Some(state),
            transitions: None,
            overlays: None,
            clip: None,
            pass: None,
            box_background: None,
            background_to_shape: false,
        }
    }

    /// Render a child widget into `area`, registering it in the DOM.
    ///
    /// Container widgets should route child rendering through this rather than
    /// building a [`RenderContext`] by hand. It is what makes the DOM describe
    /// the application: the render traversal is the real widget tree, and a
    /// child constructed inside `render` is invisible to `View::children`.
    ///
    /// In exchange the child is handed the computed style and state of its own
    /// node, so CSS reaches it. A context built directly still renders - it just
    /// registers nothing and receives no style, which is what every container
    /// did before.
    pub fn render_child(&mut self, child: &dyn View, area: Rect) {
        let clip = self.clip;
        self.render_child_with_overflow(child, area, false, clip);
    }

    /// [`render_child`](Self::render_child), with overflow and clip handling.
    ///
    /// With `overflow_hidden`, the child is clipped to this widget's box
    /// (intersected with `parent_clip`, if any); otherwise it inherits
    /// `parent_clip`.
    pub fn render_child_with_overflow(
        &mut self,
        child: &dyn View,
        area: Rect,
        overflow_hidden: bool,
        parent_clip: Option<Rect>,
    ) {
        // The clip is *this* widget's box, never the child's. `set` already
        // refuses to paint outside the area a widget was handed, so clipping a
        // child to its own area clips nothing; a child escapes only when it is
        // given an area larger than its container. Nested clips intersect, so an
        // inner `overflow: hidden` cannot widen an outer one.
        let clip = if overflow_hidden {
            match parent_clip {
                Some(outer) => self.area.intersection(&outer),
                None => Some(self.area),
            }
        } else {
            parent_clip
        };

        // The buffer carries the clip too, so a child that writes to
        // `ctx.buffer` directly - a canvas, a border helper, a user widget -
        // is clipped like one drawing through `ctx`.
        let outer = self.buffer.replace_clip(clip);
        self.paint_child(child, area, clip);
        self.buffer.replace_clip(outer);
    }

    /// Render `child` into `area` under `clip`; the body of
    /// [`render_child_with_overflow`](Self::render_child_with_overflow).
    fn paint_child(&mut self, child: &dyn View, mut area: Rect, clip: Option<Rect>) {
        // Destructured so the buffer and the pass can be borrowed at once.
        let RenderContext { buffer, pass, .. } = self;

        match pass {
            None => {
                let mut ctx = RenderContext::child_ctx_clipped(buffer, area, clip);
                child.render(&mut ctx);
                if let Some(bg) = ctx.box_background {
                    let visible = clip.map_or(Some(area), |c| area.intersection(&c));
                    if let Some(visible) = visible {
                        fill_background_under(buffer, visible, bg);
                    }
                }
            }
            Some(RenderPass::Collect { sink, parent }) => {
                let me = sink.push_styled(child.meta(), child.inline_style(), *parent);
                let mut ctx = RenderContext::child_ctx_clipped(buffer, area, clip);
                ctx.pass = Some(RenderPass::Collect {
                    sink,
                    parent: Some(me),
                });
                child.render(&mut ctx);
            }
            Some(RenderPass::Paint {
                nodes,
                next,
                css_layout,
                hits,
            }) => {
                // Pre-order, exactly as the collect pass pushed.
                let idx = **next;
                **next += 1;
                let node = nodes.get(idx);

                if *css_layout {
                    if let Some(style) = node.and_then(|n| n.style) {
                        if style.layout.display == Display::None {
                            // The subtree is not painted, but it still exists -
                            // the collect pass walked it, so the cursor has to
                            // step over all of it.
                            **next = idx + node.map_or(1, |n| n.subtree_len);
                            return;
                        }
                        if box_model::specifies_anything(style) {
                            area = box_model::apply(style, area);
                        }
                    }
                }

                // The clip the child will draw under, which is also the only
                // part of it the pointer can reach.
                let visible = match clip {
                    Some(clip) => area.intersection(&clip),
                    None => Some(area),
                };
                if let (Some(node), Some(visible)) = (node, visible) {
                    hits.push((node.id, visible));
                }

                let own_background = {
                    let mut ctx = RenderContext::child_ctx_clipped(buffer, area, clip);
                    if let Some(node) = node {
                        ctx.style = node.style;
                        ctx.state = node.state;
                    }
                    let css_layout = *css_layout;
                    ctx.pass = Some(RenderPass::Paint {
                        nodes,
                        next,
                        css_layout,
                        hits,
                    });
                    child.render(&mut ctx);
                    ctx.painted_background()
                };

                let background = own_background.resolve(node.and_then(|n| n.style));
                if let (Some(bg), Some(visible)) = (background, visible) {
                    fill_background_under(buffer, visible, bg);
                }

                // Resynchronize. The child rendered with an area the collect
                // pass never saw, so it may have produced a different number of
                // nodes; without this, every later sibling would be handed the
                // wrong node's style.
                if let Some(node) = nodes.get(idx) {
                    **next = idx + node.subtree_len;
                }
            }
        }
    }

    /// The subtrees of the next `count` children this widget will render,
    /// read without rendering them.
    ///
    /// For a container that has to know its children's CSS box *before* it
    /// lays them out - a content-sized [`Stack`](crate::widget::Stack) folds a
    /// child's `height` and margins into the slot it hands that child, and
    /// measures a child with the spacing its descendants' styles add (see
    /// [`View::measure_styled`]).
    ///
    /// Entry `k` belongs to the `k`-th call to
    /// [`render_child`](Self::render_child) (or
    /// [`render_child_with_overflow`](Self::render_child_with_overflow)) this
    /// widget makes from here on. So the caller must count exactly the
    /// children it is about to render, in order: one it skips - say, because
    /// its `needs_render()` is false - has no node and must not be counted.
    /// The walk is only meaningful for children the collect pass rendered too;
    /// a container that renders fewer children when the area is small must not
    /// peek past what it is sure to render.
    ///
    /// It is a read: the paint cursor does not move. Child `k`'s node is the
    /// cursor plus the subtree lengths of children `0..k`, which is the same
    /// arithmetic `render_child_with_overflow` resynchronizes with, so the
    /// peek and the paint agree.
    ///
    /// Every entry is `None` outside a paint pass, or when
    /// [`css_layout`](Self::css_layout) is off - CSS box properties do not
    /// apply then, so a container sees nothing to fold in. An entry is also
    /// `None` past the end of the node list.
    pub(crate) fn peek_child_subtrees(&self, count: usize) -> Vec<Option<StyledSubtree<'a>>> {
        let mut subtrees = vec![None; count];
        if let Some(RenderPass::Paint {
            nodes,
            next,
            css_layout: true,
            ..
        }) = &self.pass
        {
            let nodes: &'a [PaintNode<'a>] = nodes;
            let mut idx = **next;
            for slot in &mut subtrees {
                let Some(subtree) = StyledSubtree::at(nodes, idx) else {
                    break;
                };
                idx += subtree.nodes.len();
                *slot = Some(subtree);
            }
        }
        subtrees
    }

    /// Paint `bg` over this widget's whole box, and claim it as the box's
    /// background.
    ///
    /// The claim is what matters. Whatever the widget draws on top - its own
    /// text, a child widget - writes cells without a background, and
    /// [`Buffer::set`] replaces the whole cell, so each glyph used to punch a
    /// hole through to the terminal. When the widget is done, the cells it left
    /// without a background get `bg`, and the stylesheet's `background` does
    /// not get a say over a box the widget filled itself.
    ///
    /// Takes effect for widgets rendered through
    /// [`render_child`](Self::render_child) and for the root.
    pub fn fill_box_background(&mut self, bg: crate::style::Color) {
        for y in 0..self.area.height {
            for x in 0..self.area.width {
                let mut cell = crate::render::Cell::new(' ');
                cell.bg = Some(bg);
                self.set(x, y, cell);
            }
        }
        self.box_background = Some(bg);
    }

    /// The background claimed by [`fill_box_background`](Self::fill_box_background).
    pub(crate) fn box_background(&self) -> Option<crate::style::Color> {
        self.box_background
    }

    /// Paint the stylesheet's `background` into the widget's own shape: the
    /// cells it leaves without a background stay without one, as the corners
    /// of a CSS box with `border-radius` do.
    ///
    /// For a widget that draws a shape smaller than its box out of glyphs. Its
    /// outline is drawn in the background color, which cannot be seen on a cell
    /// of that same color.
    pub(crate) fn paint_background_to_shape(&mut self) {
        self.background_to_shape = true;
    }

    /// What the widget did about its box's background, for whoever fills under
    /// it once it is done.
    pub(crate) fn painted_background(&self) -> PaintedBackground {
        PaintedBackground {
            box_background: self.box_background,
            to_shape: self.background_to_shape,
        }
    }

    /// A context over the same buffer for a sub-area of this widget's own box.
    ///
    /// For a widget that paints part of itself somewhere else - shifting text
    /// for alignment, laying out its own internals - rather than for rendering
    /// a *child widget*, which is [`render_child`](Self::render_child)'s job
    /// and registers a DOM node.
    ///
    /// Carries across everything that describes *this node*: its computed
    /// style, its state, its transitions and the clip. The sub-area is a
    /// smaller rectangle of the same widget, not a different one, so dropping
    /// any of those makes the widget stop being styled halfway through
    /// painting itself.
    ///
    /// That is not hypothetical. This used to carry the clip alone, and
    /// `Gauge` - which carves out a sub-area for its bar - painted its fill
    /// with the built-in green no matter what `color` the stylesheet resolved
    /// for it. The ratchet was happy because the source mentioned
    /// `ctx.css_color`; the value just never reached a cell.
    ///
    /// `pass` is deliberately *not* carried: this is the same node, so
    /// registering it again would put a duplicate in the tree. Overlays are
    /// left behind for the same borrow reason `render_child` has.
    pub fn sub_ctx<'b>(&'b mut self, area: Rect) -> RenderContext<'b> {
        let clip = self.clip;
        let style = self.style;
        let state = self.state;
        let transitions = self.transitions;

        let mut ctx = RenderContext::new(self.buffer, area);
        ctx.style = style;
        ctx.state = state;
        ctx.transitions = transitions;
        if let Some(clip) = clip {
            ctx = ctx.with_clip(clip);
        }
        ctx
    }

    /// Are CSS box and gap properties being applied this frame?
    ///
    /// See [`AppBuilder::css_layout`](crate::core::app::AppBuilder::css_layout). A
    /// container should gate any CSS-derived geometry on this, so that turning
    /// the flag off really does restore the previous behavior.
    pub fn css_layout(&self) -> bool {
        matches!(
            self.pass,
            Some(RenderPass::Paint {
                css_layout: true,
                ..
            })
        )
    }

    /// Attach an overlay queue to this context
    pub fn with_overlay_queue(mut self, queue: &'a mut OverlayQueue) -> Self {
        self.overlays = Some(queue);
        self
    }

    /// Set transition values for this render context
    pub fn with_transitions(
        mut self,
        transitions: &'a std::collections::HashMap<String, f32>,
    ) -> Self {
        self.transitions = Some(transitions);
        self
    }

    /// Get current transition value for a property
    pub fn transition(&self, property: &str) -> Option<f32> {
        self.transitions.and_then(|t| t.get(property).copied())
    }

    /// Get transition value with a default fallback
    pub fn transition_or(&self, property: &str, default: f32) -> f32 {
        self.transition(property).unwrap_or(default)
    }

    /// Queue an overlay to render after the main pass.
    ///
    /// Overlays render at absolute screen coordinates, bypassing parent
    /// clipping. Use this for dropdowns, tooltips, and toasts.
    ///
    /// Returns true if the overlay was queued, false if no overlay queue
    /// is available (e.g., in test contexts).
    pub fn queue_overlay(&mut self, entry: OverlayEntry) -> bool {
        if let Some(ref mut queue) = self.overlays {
            queue.push(entry);
            true
        } else {
            false
        }
    }

    /// Get absolute screen position of this context's area
    pub fn absolute_position(&self) -> (u16, u16) {
        (self.area.x, self.area.y)
    }

    /// Check if overlay queue is available
    pub fn has_overlay_support(&self) -> bool {
        self.overlays.is_some()
    }

    /// Check if focused
    pub fn is_focused(&self) -> bool {
        self.state.map(|s| s.focused).unwrap_or(false)
    }

    /// Check if hovered
    pub fn is_hovered(&self) -> bool {
        self.state.map(|s| s.hovered).unwrap_or(false)
    }

    /// Check if disabled
    pub fn is_disabled(&self) -> bool {
        self.state.map(|s| s.disabled).unwrap_or(false)
    }

    /// Set a clipping region (absolute coordinates)
    ///
    /// When a clipping region is set, all drawing operations (`set`, `put_str`, etc.)
    /// will be restricted to this rectangle. Content outside is silently discarded.
    /// Used by containers with `overflow: hidden`.
    pub fn with_clip(mut self, clip: Rect) -> Self {
        self.clip = Some(clip);
        self
    }

    /// Get the current clipping region
    pub fn clip(&self) -> Option<Rect> {
        self.clip
    }

    /// Check if an absolute coordinate is within the clipping region
    #[inline]
    pub fn is_clipped(&self, abs_x: u16, abs_y: u16) -> bool {
        if let Some(clip) = &self.clip {
            abs_x < clip.x
                || abs_y < clip.y
                || abs_x >= clip.x.saturating_add(clip.width)
                || abs_y >= clip.y.saturating_add(clip.height)
        } else {
            false
        }
    }

    /// Create a child `Rect` from relative position and size.
    ///
    /// Input `x`/`y` are relative to this area; the returned `Rect` contains
    /// absolute buffer coordinates suitable for constructing a child context:
    /// ```
    /// # use revue::prelude::*;
    /// # let mut buffer = revue::render::Buffer::new(10, 6);
    /// # let mut ctx = RenderContext::new(&mut buffer, Rect::new(2, 1, 6, 4));
    /// # let (w, h) = (ctx.area.width, ctx.area.height);
    /// let inner = ctx.sub_area(1, 1, w - 2, h - 2);
    /// let mut child_ctx = ctx.sub_ctx(inner);
    /// # assert_eq!(inner, Rect::new(3, 2, 4, 2));
    /// # assert_eq!(child_ctx.area, inner);
    /// ```
    pub fn sub_area(&self, x: u16, y: u16, w: u16, h: u16) -> Rect {
        Rect::new(
            self.area.x.saturating_add(x),
            self.area.y.saturating_add(y),
            w.min(self.area.width.saturating_sub(x)),
            h.min(self.area.height.saturating_sub(y)),
        )
    }
}

/// The `background` a stylesheet gave this node, if it gave one.
///
/// `background` does not inherit, so a node with no rule of its own has none
/// and its parent's fill shows through.
pub(crate) fn css_background(style: Option<&Style>) -> Option<crate::style::Color> {
    let bg = style?.visual.background;
    (bg != crate::style::Color::default()).then_some(bg)
}

/// See [`RenderContext::painted_background`].
pub(crate) struct PaintedBackground {
    box_background: Option<crate::style::Color>,
    to_shape: bool,
}

impl PaintedBackground {
    /// The color to fill under the widget's cells, given its computed style:
    /// the one it filled its box with, else the stylesheet's, unless it painted
    /// that into its own shape.
    pub(crate) fn resolve(
        &self,
        style: Option<&crate::style::Style>,
    ) -> Option<crate::style::Color> {
        if self.to_shape {
            return None;
        }
        self.box_background.or_else(|| css_background(style))
    }
}

/// Give every cell in `area` that has no background yet the color `bg`.
///
/// Runs *after* the widget painted, so it goes underneath: a cell the widget -
/// or a descendant with its own background - already colored keeps its color,
/// and only what was left transparent shows this one. Painting first would not
/// work: [`Buffer::set`] replaces the whole cell, so every glyph written without
/// a background would punch a hole in the fill.
///
/// The color is the widget's own when it declared one with
/// [`RenderContext::fill_box_background`], else the node's CSS `background` -
/// the same order as everywhere else: what the builder said, then the
/// stylesheet.
pub(crate) fn fill_background_under(buffer: &mut Buffer, area: Rect, bg: crate::style::Color) {
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            if let Some(cell) = buffer.get_mut(x, y) {
                if cell.bg.is_none() {
                    cell.bg = Some(bg);
                }
            }
        }
    }
}
