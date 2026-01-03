// This file is part of `iced_rizzen` project. For the terms of use, please see the file
// called `LICENSE-BSD-3-Clause` at the top level of the `iced_rizzen` project's Git repository.

//! Contains the [`CellGrid`] widget.

#[doc(inline)]
#[allow(unused_imports)]
use super::{
    content::{Content, ContentBuilder},
    style::{Catalog, Style, StyleFn, StyleOptions},
    types::{Portion, Scrollbar, ScrollerStatus},
};
use crate::{
    core::{
        Clipboard, Element, Event, InputMethod, Length, Pixels, Point, Rectangle, Shadow, Shell,
        Size, Vector,
        border::Radius,
        keyboard,
        layout::{self, Layout, Limits, Node},
        mouse, overlay, renderer,
        time::{Duration, Instant},
        touch,
        widget::{Id, Operation, Tree, Widget, operation, tree},
        window,
    },
    new_core::range::Range,
    widget::cellgrid::style::{Component, EndStyle},
};
pub use core::any::Any;
use iced_widget::core::{Background, Border, Color};
pub use operation::scrollable::{AbsoluteOffset, RelativeOffset};

pub const GRID_LINE_WIDTH: f32 = 0.5;
pub const PAGE_INDICATOR_WIDTH: f32 = 1.0;

/// The scrollable [`CellGrid`]` container.
pub struct CellGrid<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
    // Content
    content: Content<'a, Message, Theme, Renderer>,
    id: Option<Id>,
    last_status: Option<ScrollerStatus>,

    // Layout
    height: Length,
    width: Length,
    column_labels_height: Range,
    column_labels_resize: bool,
    row_labels_width: Range,
    row_labels_resize: bool,
    #[allow(unused)]
    snap_to_edge: bool,
    scrollbar: Scrollbar,
    display_scrollbars: bool,
    display_gap: bool,
    resize_hover_size: f32,
    resize_hover_size2: f32,

    // Events
    on_scroll: Option<Box<dyn Fn(Viewport) -> Message + 'a>>,
    #[allow(clippy::type_complexity)]
    on_resized: Option<
        // Option<Id>: optional widget identifier.
        // Portion: portion of properties.
        // usize: column/row number within the portion.
        // f32: new size.
        Box<dyn Fn(Option<Id>, Portion, usize, f32) -> Message + 'a>,
    >,
    on_resizing: Option<
        // Option<Id>: optional widget identifier.
        // Portion: portion of properties.
        // usize: column/row number within the portion.
        // f32: new size.
        Box<dyn Fn(Option<Id>, Portion, usize, f32) -> Message + 'a>,
    >,

    // Styling
    page_indicator_width: f32,
    grid_line_width: f32,
    display_grid_lines: bool,
    guideline_full_length: bool,
    guideline_stippled: bool,
    scrollbar_rail: bool,
    scrollbar_full_length: bool,
    class: Theme::Class<'a>,
    style_options: StyleOptions,
}

impl<'a, Message, Theme, Renderer> CellGrid<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Theme: Catalog + 'a,
    Message: std::clone::Clone + 'a,
{
    /// Creates a [`CellGrid`] using the supplied [`Content`], which is assumed
    /// to be created by [`ContentBuilder`].
    ///
    /// Manually creating [`Content`] may resulting in panics to occur, as no
    /// additional structure checks is done in [`CellGrid`], as [`ContentBuilder`]
    /// ensure a valid [`Content`] is returned, via the `.into()` function.
    pub fn new(content: Content<'a, Message, Theme, Renderer>) -> Self {
        Self {
            // Content
            content,
            id: None,
            last_status: None,

            // Layout
            height: Length::Shrink,
            width: Length::Shrink,
            column_labels_height: Range::new(20, 52),
            column_labels_resize: false,
            row_labels_width: Range::new(20, 52),
            row_labels_resize: false,
            snap_to_edge: false,
            scrollbar: Scrollbar::default(),
            display_scrollbars: true, // Display even if content fits in limits.
            display_gap: true,
            resize_hover_size: 3.0,
            resize_hover_size2: 6.0,

            // Events
            on_scroll: None,
            #[allow(clippy::type_complexity)]
            on_resized: None,
            on_resizing: None,

            // Styling
            page_indicator_width: PAGE_INDICATOR_WIDTH,
            grid_line_width: GRID_LINE_WIDTH,
            scrollbar_rail: true,
            display_grid_lines: false,
            guideline_full_length: false,
            guideline_stippled: true,
            scrollbar_full_length: false,
            class: Theme::default(),
            style_options: StyleOptions::default(),
        }
    }

    /// Sets the [`Id`] of the [`CellGrid`].
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    // ----- Layout

    /// Sets the height of the widget.
    pub fn height(mut self, length: Length) -> Self {
        self.height = length;
        self
    }

    /// Sets the width of the widget.
    pub fn width(mut self, length: Length) -> Self {
        self.width = length;
        self
    }

    /// Sets the column labels height range.
    pub fn column_labels_height(mut self, range: Range) -> Self {
        self.column_labels_height = range;
        self
    }

    /// Sets whether the column labels height can be resized.
    pub fn column_labels_resize(mut self, boolean: bool) -> Self {
        self.column_labels_resize = boolean;
        self
    }

    /// Sets the row labels width range.
    pub fn row_labels_width(mut self, range: Range) -> Self {
        self.row_labels_width = range;
        self
    }

    /// Sets whether the row labels width can be resized.
    pub fn row_labels_resize(mut self, boolean: bool) -> Self {
        self.row_labels_resize = boolean;
        self
    }

    /* Future feature.
    /// Indicate whether scrolling must snap to the dividers.
    pub fn snap_to_edge(mut self, snap: bool) -> Self {
        self.snap_to_edge = snap;
        self
    }
    */

    /// Change the scrollbar style.
    pub fn scrollbar(mut self, scrollbar: Scrollbar) -> Self {
        self.scrollbar = scrollbar;
        self
    }

    /// Indicate whether scrollbars are always displayed.
    ///
    /// Default is `true` to always display the scrollbars.
    pub fn display_scrollbars(mut self, display: bool) -> Self {
        self.display_scrollbars = display;
        self
    }

    /// Indicate whether the gap between the scrollbars is filled.
    ///
    /// Default is `true` to always fill in the gap between scrollbars.
    pub fn display_gap(mut self, fill: bool) -> Self {
        self.display_gap = fill;
        self
    }

    /// Sets the resize detection space on either side of the column's edge or
    /// row's edge.
    pub fn resize_hover_size(mut self, size: f32) -> Self {
        self.resize_hover_size = size.min(1.0);
        self.resize_hover_size2 = self.resize_hover_size * 2.0;
        self
    }

    // ----- Events

    /// Sets a function to call when the [`CellGrid`] is scrolled.
    ///
    /// The function takes the [`Viewport`] of the [`CellGrid`]
    pub fn on_scroll(mut self, f: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(f));
        self
    }

    /// Sets the message that will be produced when a [`CellGrid`] has been resizing.
    /// Setting this will enable the resizing interaction.
    ///
    ///  * `Option<Id>`: Widget Id.
    ///  * `Portion`: portion of properties.
    ///  * `usize`: column/row number within the portion.
    ///  * `f32`: new size.
    pub fn on_resized(
        mut self,
        function: impl Fn(Option<Id>, Portion, usize, f32) -> Message + 'a,
    ) -> Self {
        self.on_resized = Some(Box::new(function));
        self
    }

    /// Sets the message that will be produced when a [`CellGrid`] is currently
    /// resizing. Setting this requires [`CellGrid::on_resized()`] to be set.
    ///
    ///  * `Option<Id>`: Widget Id.
    ///  * `Portion`: portion of properties.
    ///  * `usize`: column/row number within the portion.
    ///  * `f32`: new size.
    pub fn on_resizing(
        mut self,
        function: impl Fn(Option<Id>, Portion, usize, f32) -> Message + 'a,
    ) -> Self {
        self.on_resizing = Some(Box::new(function));
        self
    }

    // ----- Styling

    /// Sets the page indicator width.
    ///
    /// Default is 1.0.
    pub fn page_indicator_width(mut self, width: impl Into<Pixels>) -> Self {
        self.page_indicator_width = width.into().0;
        self
    }

    /// Sets the grid line width.
    ///
    /// Default is 0.5.
    pub fn grid_line_width(mut self, width: impl Into<Pixels>) -> Self {
        self.grid_line_width = width.into().0;
        self
    }

    /// Sets whether the grid lines are displayed. Useful when cell's don't have
    /// their own borders.
    ///
    /// Default is `false` to not display the grid lines.
    pub fn display_grid_lines(mut self, boolean: bool) -> Self {
        self.display_grid_lines = boolean;
        self
    }

    /// Sets whether the resizing guideline are displayed at full length or to
    /// content size.
    ///
    /// Default is `false` to display guideline to content size.
    pub fn guideline_full_length(mut self, boolean: bool) -> Self {
        self.guideline_full_length = boolean;
        self
    }

    /// Sets whether the resizing guideline are displayed stippled line or solid
    /// line.
    ///
    /// Default is `true` to display guideline as a stippled line.
    pub fn guideline_stippled(mut self, boolean: bool) -> Self {
        self.guideline_stippled = boolean;
        self
    }

    /// Sets whether the scrollbar rail is displayed or not.
    ///
    /// Default is `true` to display.
    pub fn scrollbar_rail(mut self, boolean: bool) -> Self {
        self.scrollbar_rail = boolean;
        self
    }

    /// Sets whether the scrollbar are displayed at full length of viewport or
    /// excluding the label area.
    ///
    /// Default is `false` to display scrollbars excluding labels areas.
    pub fn scrollbar_full_length(mut self, boolean: bool) -> Self {
        self.scrollbar_full_length = boolean;
        self
    }

    /// Depending on the colouring of the content, some [`CellGrid`] components
    /// may be difficult to see. This function can override the theme colouring
    /// for certain components: background, grid lines, page break, or resizing
    /// guide line.
    ///
    /// Note: Invalid component simply results in no change.
    pub fn color(mut self, component: Component, color: Color) -> Self {
        match component {
            Component::Background => self.style_options.background = Some(color),
            Component::GridLines => self.style_options.grid_line = Some(color),
            Component::PageBreak => self.style_options.page_break = Some(color),
            Component::Resizing => self.style_options.resizing = Some(color),
            _ => {}
        }
        self
    }

    /// Can specify a different end style for certain components: rail, or scroller.
    ///
    /// Note: Invalid component simply results in no change.
    pub fn end_style(mut self, component: Component, end_style: EndStyle) -> Self {
        match component {
            Component::Rail => self.style_options.rail_ends = Some(end_style),
            Component::Scroller => self.style_options.scroller_ends = Some(end_style),
            _ => {}
        }
        self
    }

    /// Sets the default style of the [`CellGrid`] text.
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for CellGrid<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: renderer::Renderer + 'a,
    Theme: Catalog + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        self.content.elements.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.content.elements);
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Shrink,
            height: Length::Shrink,
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let state = tree.state.downcast_mut::<State>();
        if !state.valid_grid {
            // Determine the corner width and height.
            let mut height = self.column_labels_height.min();
            let mut min = Size { height, width: 0.0 };
            if !self.content.layout.properties_left.is_empty() {
                for (i, properties) in self
                    .content
                    .layout
                    .properties_left
                    .properties
                    .iter()
                    .enumerate()
                {
                    let index = 1 + i;
                    let node = self.content.elements[index].as_widget_mut().layout(
                        &mut tree.children[index],
                        renderer,
                        &Limits::new(
                            min,
                            Size {
                                width: properties.size,
                                height: self.column_labels_height.max(),
                            },
                        ),
                    );
                    height = height.max(node.bounds().height);
                }
            }
            if !self.content.layout.properties_right.is_empty() {
                for (i, properties) in self
                    .content
                    .layout
                    .properties_right
                    .properties
                    .iter()
                    .enumerate()
                {
                    let index = self.content.layout.index_up_right + i;
                    let node = self.content.elements[index].as_widget_mut().layout(
                        &mut tree.children[index],
                        renderer,
                        &Limits::new(
                            min,
                            Size {
                                width: properties.size,
                                height: self.column_labels_height.max(),
                            },
                        ),
                    );
                    height = height.max(node.bounds().height);
                }
            }
            let mut width = self.row_labels_width.min();
            min = Size { width, height: 0.0 };
            if !self.content.layout.properties_up.is_empty() {
                for (i, properties) in self
                    .content
                    .layout
                    .properties_up
                    .properties
                    .iter()
                    .enumerate()
                {
                    let index = 1 + self.content.layout.properties_left.len() + i;
                    let node = self.content.elements[index].as_widget_mut().layout(
                        &mut tree.children[index],
                        renderer,
                        &Limits::new(
                            min,
                            Size {
                                width: self.row_labels_width.max(),
                                height: properties.size,
                            },
                        ),
                    );
                    width = width.max(node.bounds().width);
                }
            }
            if !self.content.layout.properties_down.is_empty() {
                for (i, properties) in self
                    .content
                    .layout
                    .properties_down
                    .properties
                    .iter()
                    .enumerate()
                {
                    let index = self.content.layout.index_down_left + i;
                    let node = self.content.elements[index].as_widget_mut().layout(
                        &mut tree.children[index],
                        renderer,
                        &Limits::new(
                            min,
                            Size {
                                width: self.row_labels_width.max(),
                                height: properties.size,
                            },
                        ),
                    );
                    width = width.max(node.bounds().width);
                }
            }
            state.corner = Size { width, height };

            // Update properties offsets.
            state.offsets_left = Vec::with_capacity(self.content.layout.properties_left.len());
            for property in &self.content.layout.properties_left.properties {
                state.offsets_left.push(property.offset + width);
            }
            state.pages_left = Vec::with_capacity(self.content.layout.properties_left.pages.len());
            for page in &self.content.layout.properties_left.pages {
                state.pages_left.push(page + width);
            }
            state.offsets_up =
                Vec::with_capacity(self.content.layout.properties_up.properties.len());
            for property in &self.content.layout.properties_up.properties {
                state.offsets_up.push(property.offset + height);
            }
            state.pages_up = Vec::with_capacity(self.content.layout.properties_up.pages.len());
            for page in &self.content.layout.properties_up.pages {
                state.pages_up.push(page + height);
            }
            state.offsets_right = Vec::with_capacity(self.content.layout.properties_right.len());
            state.pages_right =
                Vec::with_capacity(self.content.layout.properties_right.pages.len());
            if let Some(first) = self.content.layout.properties_right.properties.first() {
                for property in &self.content.layout.properties_right.properties {
                    state.offsets_right.push(property.offset - first.offset);
                }
                for page in &self.content.layout.properties_right.pages {
                    state.pages_right.push(page - first.offset);
                }
            }
            state.offsets_down = Vec::with_capacity(self.content.layout.properties_down.len());
            state.pages_down = Vec::with_capacity(self.content.layout.properties_down.pages.len());
            if let Some(first) = self.content.layout.properties_down.properties.first() {
                for property in &self.content.layout.properties_down.properties {
                    state.offsets_down.push(property.offset - first.offset);
                }
                for page in &self.content.layout.properties_down.pages {
                    state.pages_down.push(page - first.offset);
                }
            }

            // Nodes of up left regions
            state.nodes_up_left = Vec::with_capacity(self.content.active_up_left.len());
            state
                .nodes_up_left
                .push(self.content.elements[0].as_widget_mut().layout(
                    &mut tree.children[0],
                    renderer,
                    &Limits::new(state.corner, state.corner),
                ));
            for (i, (properties, offset)) in self
                .content
                .layout
                .properties_left
                .properties
                .iter()
                .zip(&state.offsets_left)
                .enumerate()
            {
                let size = Size {
                    width: properties.size,
                    ..state.corner
                };
                let index = 1 + i;
                let node = self.content.elements[index].as_widget_mut().layout(
                    &mut tree.children[index],
                    renderer,
                    &Limits::new(min, size),
                );
                state.nodes_up_left.push(
                    Node::with_children(size, node.children().to_vec())
                        .move_to(Point { x: *offset, y: 0.0 }),
                );
            }
            for (i, (properties, offset)) in self
                .content
                .layout
                .properties_up
                .properties
                .iter()
                .zip(&state.offsets_up)
                .enumerate()
            {
                let size = Size {
                    width,
                    height: properties.size,
                };
                let index = self.content.layout.properties_left.len() + i;
                let node = self.content.elements[index].as_widget_mut().layout(
                    &mut tree.children[index],
                    renderer,
                    &Limits::new(min, size),
                );
                state.nodes_up_left.push(
                    Node::with_children(size, node.children().to_vec())
                        .move_to(Point { y: *offset, x: 0.0 }),
                );
            }
            if !self.content.layout.properties_left.is_empty()
                && !self.content.layout.properties_up.is_empty()
            {
                let index = 1
                    + self.content.layout.properties_left.len()
                    + self.content.layout.properties_up.len();
                for (y, (row, offset_row)) in self
                    .content
                    .layout
                    .properties_up
                    .properties
                    .iter()
                    .zip(&state.offsets_up)
                    .enumerate()
                {
                    let index_row = index + y * state.offsets_left.len();
                    for (x, (column, offset_column)) in self
                        .content
                        .layout
                        .properties_left
                        .properties
                        .iter()
                        .zip(&state.offsets_left)
                        .enumerate()
                    {
                        let i = index_row + x;
                        state.nodes_up_left.push(
                            self.content.elements[i]
                                .as_widget_mut()
                                .layout(
                                    &mut tree.children[i],
                                    renderer,
                                    &Limits::new(
                                        min,
                                        Size {
                                            width: column.size,
                                            height: row.size,
                                        },
                                    ),
                                )
                                .move_to(Point {
                                    x: *offset_column,
                                    y: *offset_row,
                                }),
                        );
                    }
                }
            }

            // Nodes of up right region
            state.nodes_up_right = Vec::with_capacity(self.content.active_up_right.len());
            for (i, (properties, offset)) in self
                .content
                .layout
                .properties_right
                .properties
                .iter()
                .zip(&state.offsets_right)
                .enumerate()
            {
                let size = Size {
                    width: properties.size,
                    height,
                };
                let index = self.content.layout.index_up_right + i;
                let node = self.content.elements[index].as_widget_mut().layout(
                    &mut tree.children[index],
                    renderer,
                    &Limits::new(min, size),
                );
                state.nodes_up_right.push(
                    Node::with_children(size, node.children().to_vec())
                        .move_to(Point { x: *offset, y: 0.0 }),
                );
            }
            if !self.content.layout.properties_right.is_empty()
                && !self.content.layout.properties_up.is_empty()
            {
                let index =
                    self.content.layout.index_up_right + self.content.layout.properties_right.len();
                for (y, (row, offset_row)) in self
                    .content
                    .layout
                    .properties_up
                    .properties
                    .iter()
                    .zip(&state.offsets_up)
                    .enumerate()
                {
                    let index_row = index + y * self.content.layout.properties_right.len();
                    for (x, (column, offset_column)) in self
                        .content
                        .layout
                        .properties_right
                        .properties
                        .iter()
                        .zip(&state.offsets_right)
                        .enumerate()
                    {
                        let i = index_row + x;
                        state.nodes_up_right.push(
                            self.content.elements[i]
                                .as_widget_mut()
                                .layout(
                                    &mut tree.children[i],
                                    renderer,
                                    &Limits::new(
                                        min,
                                        Size {
                                            width: column.size,
                                            height: row.size,
                                        },
                                    ),
                                )
                                .move_to(Point {
                                    x: *offset_column,
                                    y: *offset_row,
                                }),
                        );
                    }
                }
            }

            // Nodes of the down left region.
            state.nodes_down_left = Vec::with_capacity(self.content.active_down_left.len());
            for (i, (properties, offset)) in self
                .content
                .layout
                .properties_down
                .properties
                .iter()
                .zip(&state.offsets_down)
                .enumerate()
            {
                let size = Size {
                    width,
                    height: properties.size,
                };
                let index = self.content.layout.index_down_left + i;
                let node = self.content.elements[index].as_widget_mut().layout(
                    &mut tree.children[index],
                    renderer,
                    &Limits::new(min, size),
                );
                state.nodes_down_left.push(
                    Node::with_children(size, node.children().to_vec())
                        .move_to(Point { y: *offset, x: 0.0 }),
                );
            }
            if !self.content.layout.properties_down.is_empty()
                && !self.content.layout.properties_left.is_empty()
            {
                let index =
                    self.content.layout.index_down_left + self.content.layout.properties_down.len();
                for (y, (row, offset_row)) in self
                    .content
                    .layout
                    .properties_down
                    .properties
                    .iter()
                    .zip(&state.offsets_down)
                    .enumerate()
                {
                    let index_row = index + y * self.content.layout.properties_left.len();
                    for (x, (column, offset_column)) in self
                        .content
                        .layout
                        .properties_left
                        .properties
                        .iter()
                        .zip(&state.offsets_left)
                        .enumerate()
                    {
                        let i = index_row + x;
                        state.nodes_down_left.push(
                            self.content.elements[i]
                                .as_widget_mut()
                                .layout(
                                    &mut tree.children[i],
                                    renderer,
                                    &Limits::new(
                                        min,
                                        Size {
                                            width: column.size,
                                            height: row.size,
                                        },
                                    ),
                                )
                                .move_to(Point {
                                    x: *offset_column,
                                    y: *offset_row,
                                }),
                        );
                    }
                }
            }

            // Nodes of the down right region.
            state.nodes_down_right = Vec::with_capacity(self.content.active_down_right.len());
            if !self.content.layout.properties_down.is_empty()
                && !self.content.layout.properties_right.is_empty()
            {
                for (y, (row, offset_row)) in self
                    .content
                    .layout
                    .properties_down
                    .properties
                    .iter()
                    .zip(&state.offsets_down)
                    .enumerate()
                {
                    let index_row = self.content.layout.index_down_right
                        + y * self.content.layout.properties_right.len();
                    for (x, (column, offset_column)) in self
                        .content
                        .layout
                        .properties_right
                        .properties
                        .iter()
                        .zip(&state.offsets_right)
                        .enumerate()
                    {
                        let i = index_row + x;
                        state.nodes_down_right.push(
                            self.content.elements[i]
                                .as_widget_mut()
                                .layout(
                                    &mut tree.children[i],
                                    renderer,
                                    &Limits::new(
                                        min,
                                        Size {
                                            width: column.size,
                                            height: row.size,
                                        },
                                    ),
                                )
                                .move_to(Point {
                                    x: *offset_column,
                                    y: *offset_row,
                                }),
                        );
                    }
                }
            }

            state.scrollable = self.content.layout.size_scrolling.pixels;
            state.valid_grid = true;
        }

        // Widget size, viewport size, and if scrollbars are to be displayed.
        // Total size is content plus labels, used in scrolling.
        state.total = Size {
            width: self.content.layout.size.pixels.width + state.corner.width,
            height: self.content.layout.size.pixels.height + state.corner.height,
        };
        state.widget = state.total;
        state.viewport = state.total;
        state.scrollbar_width = self.scrollbar.width() + 2.0 * self.scrollbar.margin().sides();
        state.scrollbar_total_width =
            state.scrollbar_width + self.scrollbar.spacing().unwrap_or(0.0);
        let mut show_x = false;
        let mut show_y = false;
        let mut scrollbars_gap = false;
        let mut diff_width = limits.max().width - state.widget.width;
        let mut diff_height = limits.max().height - state.widget.height;
        if self.display_scrollbars || (diff_width < 0.0 && diff_height < 0.0) {
            // Always display scrollbars or both directions of content are larger than
            // widget limits.
            // Both scrollbars to be displayed.
            if self.scrollbar.spacing().is_some() {
                // Make space for non-overlay scrollbars.
                state.widget.width += state.scrollbar_total_width;
                state.widget.height += state.scrollbar_total_width;
                diff_width -= state.scrollbar_total_width;
                diff_height -= state.scrollbar_total_width;
            }
            show_x = true;
            show_y = true;
            scrollbars_gap = true;
        } else if diff_width >= 0.0 && diff_height >= 0.0 {
            // Both directions of content are smaller than or equal to widget limits.
            // No scrollbars to be displayed.
        } else if diff_width < 0.0 {
            // Horizontal direction of content is larger than widget limit.
            show_x = true;
            if self.scrollbar.spacing().is_some() {
                state.widget.height += state.scrollbar_total_width;
                diff_height -= state.scrollbar_total_width;
            }
            if diff_height < 0.0 {
                show_y = true;
                scrollbars_gap = true;
                if self.scrollbar.spacing().is_some() {
                    state.widget.width += state.scrollbar_total_width;
                    diff_width -= state.scrollbar_total_width;
                }
            }
        } else {
            // Vertical direction of content is larger than widget limit.
            show_y = true;
            if self.scrollbar.spacing().is_some() {
                state.widget.width += state.scrollbar_total_width;
                diff_width -= state.scrollbar_total_width;
            }
            if diff_width < 0.0 {
                show_x = true;
                scrollbars_gap = true;
                if self.scrollbar.spacing().is_some() {
                    state.widget.height += state.scrollbar_total_width;
                    diff_height -= state.scrollbar_total_width;
                }
            }
        }
        state.scrollbars_gap = scrollbars_gap;
        match self.width {
            Length::Shrink => {
                if diff_width < 0.0 {
                    state.widget.width += diff_width;
                    state.viewport.width += diff_width;
                }
            }
            Length::Fixed(value) => {
                let diff = value.min(limits.max().width) - state.widget.width;
                state.widget.width += diff;
                state.viewport.width += diff;
            }
            _ => {
                state.widget.width += diff_width;
                state.viewport.width += diff_width;
            }
        }
        match self.height {
            Length::Shrink => {
                if diff_height < 0.0 {
                    state.widget.height += diff_height;
                    state.viewport.height += diff_height;
                }
            }
            Length::Fixed(value) => {
                let diff = value.min(limits.max().height) - state.widget.height;
                state.widget.height += diff;
                state.viewport.height += diff;
            }
            _ => {
                state.widget.height += diff_height;
                state.viewport.height += diff_height;
            }
        }
        state.widget.height = state.widget.height.max(0.0);
        state.widget.width = state.widget.width.max(0.0);
        state.viewport.height = state.viewport.height.max(0.0);
        state.viewport.width = state.viewport.width.max(0.0);

        // View area sizes
        state.up_left = Size {
            width: (state.corner.width + self.content.layout.properties_left.size)
                .min(state.viewport.width),
            height: (state.corner.height + self.content.layout.properties_up.size)
                .min(state.viewport.height),
        };
        state.up_right = Size {
            width: self
                .content
                .layout
                .properties_right
                .size
                .min(state.viewport.width - state.up_left.width)
                .max(0.0),
            height: state.up_left.height,
        };
        state.down_left = Size {
            height: self
                .content
                .layout
                .properties_down
                .size
                .min(state.viewport.height - state.up_left.height)
                .max(0.0),
            width: state.up_left.width,
        };
        state.down_right = Size {
            height: state.down_left.height,
            width: state.up_right.width,
        };

        // Handle the initial offset
        if state.initial_offset
            && let Some(offset) = self.content.layout.scrolled_offset
        {
            if state.widget.width < state.total.width {
                state.offset_x = Offset::Absolute(offset.x);
            }
            if state.widget.height < state.total.height {
                state.offset_y = Offset::Absolute(offset.y);
            }
            state.initial_offset = false;
        }

        // Scrollbar and scroller bounds
        let (scrollbar_x, rail_x) = if show_x {
            // Scrollbar
            let mut width = state.widget.width;
            let mut x = 0.0;
            if state.scrollbars_gap {
                width -= state.scrollbar_total_width;
            }
            if !self.scrollbar_full_length {
                width -= state.corner.width;
                x += state.corner.width;
            }
            let scrollbar = Rectangle {
                y: state.widget.height - state.scrollbar_total_width,
                x,
                height: state.scrollbar_total_width,
                width,
            };

            // Rail
            let rail = Rectangle {
                y: state.scrollbar_total_width
                    - self.scrollbar.margin().sides()
                    - self.scrollbar.width(),
                x: self.scrollbar.margin().ends(),
                height: self.scrollbar.width(),
                width: width - 2.0 * self.scrollbar.margin().ends(),
            };

            // Scroller
            state.ratio_content_viewport_x = state.up_right.width / state.scrollable.width;
            if state.ratio_content_viewport_x > 0.0 && state.ratio_content_viewport_x < 1.0 {
                let size = (width * state.ratio_content_viewport_x).max(self.scrollbar.minimum());
                let travel = width - size;
                let offset_max = state.scrollable.width - state.up_right.width;
                let ratio = travel / offset_max;
                let offset = state.offset_x.absolute(offset_max);
                state.offset_x = Offset::Absolute(offset); // Ensure existing offset is in bounds.
                state.horizontal = Some(Scroller {
                    size: Size {
                        width: size,
                        height: self.scrollbar.scroller_width(),
                    },
                    travel,
                    position: offset * ratio,
                    offset_max,
                });
            } else {
                state.horizontal = None;
            }
            (scrollbar, rail)
        } else {
            (
                Rectangle::with_size(Size::ZERO),
                Rectangle::with_size(Size::ZERO),
            )
        };
        let (scrollbar_y, rail_y) = if show_y {
            // Scrollbar
            let mut height = state.widget.height;
            let mut y = 0.0;
            if state.scrollbars_gap {
                height -= state.scrollbar_total_width;
            }
            if !self.scrollbar_full_length {
                height -= state.corner.height;
                y += state.corner.height;
            }
            let scrollbar = Rectangle {
                x: state.widget.width - state.scrollbar_total_width,
                y,
                width: state.scrollbar_total_width,
                height,
            };

            // Rail
            let rail = Rectangle {
                x: state.scrollbar_total_width
                    - self.scrollbar.margin().sides()
                    - self.scrollbar.width(),
                y: self.scrollbar.margin().ends(),
                width: self.scrollbar.width(),
                height: height - 2.0 * self.scrollbar.margin().ends(),
            };

            // Scroller
            state.ratio_content_viewport_y = state.down_left.height / state.scrollable.height;
            if state.ratio_content_viewport_y > 0.0 && state.ratio_content_viewport_y < 1.0 {
                let size = (height * state.ratio_content_viewport_y).max(self.scrollbar.minimum());
                let travel = height - size;
                let offset_max = state.scrollable.height - state.down_left.height;
                let ratio = travel / offset_max;
                let offset = state.offset_y.absolute(offset_max);
                state.offset_y = Offset::Absolute(offset); // Ensure existing offset is in bounds.
                state.vertical = Some(Scroller {
                    size: Size {
                        height: size,
                        width: self.scrollbar.scroller_width(),
                    },
                    travel,
                    position: offset * ratio,
                    offset_max,
                });
            } else {
                state.vertical = None;
            }
            (scrollbar, rail)
        } else {
            (
                Rectangle::with_size(Size::ZERO),
                Rectangle::with_size(Size::ZERO),
            )
        };

        // Construct the node tree.
        Node::with_children(
            state.widget,
            vec![
                Node::with_children(
                    state.viewport,
                    vec![
                        Node::with_children(state.up_left, state.nodes_up_left.clone()),
                        Node::with_children(state.up_right, state.nodes_up_right.clone()).move_to(
                            Point {
                                x: state.up_left.width,
                                y: 0.0,
                            },
                        ),
                        Node::with_children(state.down_left, state.nodes_down_left.clone())
                            .move_to(Point {
                                x: 0.0,
                                y: state.up_left.height,
                            }),
                        Node::with_children(state.down_right, state.nodes_down_right.clone())
                            .move_to(Point {
                                x: state.up_left.width,
                                y: state.up_left.height,
                            }),
                    ],
                ),
                Node::with_children(
                    state.widget,
                    vec![
                        Node::with_children(
                            Size {
                                width: scrollbar_x.width,
                                height: scrollbar_x.height,
                            },
                            vec![
                                Node::new(Size {
                                    width: rail_x.width,
                                    height: rail_x.height,
                                })
                                .move_to(Point {
                                    x: rail_x.x,
                                    y: rail_x.y,
                                }),
                            ],
                        )
                        .move_to(Point {
                            x: scrollbar_x.x,
                            y: scrollbar_x.y,
                        }),
                        Node::with_children(
                            Size {
                                width: scrollbar_y.width,
                                height: scrollbar_y.height,
                            },
                            vec![
                                Node::new(Size {
                                    width: rail_y.width,
                                    height: rail_y.height,
                                })
                                .move_to(Point {
                                    x: rail_y.x,
                                    y: rail_y.y,
                                }),
                            ],
                        )
                        .move_to(Point {
                            x: scrollbar_y.x,
                            y: scrollbar_y.y,
                        }),
                    ],
                ),
            ],
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let (viewport, frozen, top, left, both, _horizontal, _vertical) = layout_areas(&layout);
        let translation = state.translation();
        operation.scrollable(
            self.id.as_ref(),
            both.bounds(),
            Rectangle::with_size(Size {
                width: self.content.layout.properties_right.size,
                height: self.content.layout.properties_down.size,
            }),
            translation,
            state,
        );
        operation.container(self.id.as_ref(), viewport.bounds());
        operation.traverse(&mut |operation| {
            for (i, layout) in frozen.children().enumerate() {
                self.content.elements[i].as_widget_mut().operate(
                    &mut tree.children[i],
                    layout,
                    renderer,
                    operation,
                );
            }
            for (i, layout) in top.children().enumerate() {
                let index = self.content.layout.index_up_right + i;
                self.content.elements[index].as_widget_mut().operate(
                    &mut tree.children[index],
                    layout,
                    renderer,
                    operation,
                );
            }
            for (i, layout) in left.children().enumerate() {
                let index = self.content.layout.index_down_left + i;
                self.content.elements[index].as_widget_mut().operate(
                    &mut tree.children[index],
                    layout,
                    renderer,
                    operation,
                );
            }
            for (i, layout) in both.children().enumerate() {
                let index = self.content.layout.index_down_right + i;
                self.content.elements[index].as_widget_mut().operate(
                    &mut tree.children[index],
                    layout,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let (_viewport, frozen, top, left, both, horizontal, vertical) = layout_areas(&layout);
        let over_horizontal = cursor.is_over(horizontal.bounds());
        let over_vertical = cursor.is_over(vertical.bounds());
        let last_offsets = (state.offset_x, state.offset_y);
        let mut drag_change = false;

        // Check last scrolled.
        if let Some(last_scrolled) = state.last_scrolled {
            let clear_transaction = match event {
                Event::Mouse(
                    mouse::Event::ButtonPressed(_)
                    | mouse::Event::ButtonReleased(_)
                    | mouse::Event::CursorLeft,
                ) => true,
                Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    last_scrolled.elapsed() > Duration::from_millis(100)
                }
                _ => last_scrolled.elapsed() > Duration::from_millis(1500),
            };
            if clear_transaction {
                state.last_scrolled = None;
            }
        }

        state.is_resize_hovered = None;
        if self.on_resized.is_some() {
            let translation = state.translation();
            if cursor.position_over(frozen.bounds()).is_some() {
                for (i, (property, offset)) in self
                    .content
                    .layout
                    .properties_left
                    .properties
                    .iter()
                    .zip(&state.offsets_left)
                    .enumerate()
                {
                    if property.range.is_some()
                        && let Some(position) = cursor.position_over(Rectangle {
                            x: frozen.bounds().x + *offset + property.size - self.resize_hover_size,
                            y: frozen.bounds().y,
                            width: self.resize_hover_size2,
                            height: state.corner.height,
                        })
                    {
                        state.is_resize_hovered = Some((Portion::Left, i, position.x));
                        break;
                    }
                }
                if state.is_resize_hovered.is_none() {
                    for (i, (property, offset)) in self
                        .content
                        .layout
                        .properties_up
                        .properties
                        .iter()
                        .zip(&state.offsets_up)
                        .enumerate()
                    {
                        if property.range.is_some()
                            && let Some(position) = cursor.position_over(Rectangle {
                                y: frozen.bounds().y + *offset + property.size
                                    - self.resize_hover_size,
                                x: frozen.bounds().x,
                                height: self.resize_hover_size2,
                                width: state.corner.width,
                            })
                        {
                            state.is_resize_hovered = Some((Portion::Up, i, position.y));
                            break;
                        }
                    }
                }
            } else if cursor.position_over(top.bounds()).is_some() {
                let shift = translation.x + self.resize_hover_size;
                for (i, (property, offset)) in self
                    .content
                    .layout
                    .properties_right
                    .properties
                    .iter()
                    .zip(&state.offsets_right)
                    .enumerate()
                {
                    if property.range.is_some()
                        && let Some(position) = cursor.position_over(Rectangle {
                            x: top.bounds().x + offset + property.size - shift,
                            y: top.bounds().y,
                            width: self.resize_hover_size2,
                            height: state.corner.height,
                        })
                    {
                        state.is_resize_hovered = Some((Portion::Right, i, position.x));
                        break;
                    }
                }
            } else if cursor.position_over(left.bounds()).is_some() {
                let shift = translation.x + self.resize_hover_size;
                for (i, (property, offset)) in self
                    .content
                    .layout
                    .properties_down
                    .properties
                    .iter()
                    .zip(&state.offsets_down)
                    .enumerate()
                {
                    if property.range.is_some()
                        && let Some(position) = cursor.position_over(Rectangle {
                            y: left.bounds().y + *offset + property.size - shift,
                            x: left.bounds().x,
                            height: self.resize_hover_size2,
                            width: state.corner.width,
                        })
                    {
                        state.is_resize_hovered = Some((Portion::Down, i, position.y));
                        break;
                    }
                }
            }
        }

        // Handle all events for the CellGrid widget.
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let Some(scroller_grabbed_at) = state.scroller_grabbed_at_x
                    && let Some(cursor_position) = cursor.land().position()
                {
                    state.scroll_x_to(scroller_grabbed_at, cursor_position, &horizontal.bounds());
                    let _ = notify_scroll(state, &self.on_scroll, shell);
                    shell.capture_event();
                } else if let Some(scroller_grabbed_at) = state.scroller_grabbed_at_y
                    && let Some(cursor_position) = cursor.land().position()
                {
                    state.scroll_y_to(scroller_grabbed_at, cursor_position, &vertical.bounds());
                    let _ = notify_scroll(state, &self.on_scroll, shell);
                    shell.capture_event();
                } else if let Some((portion, index, origin, old_diff, size)) = state.drag
                    && let Some(position) = cursor.land().position()
                {
                    let (position, property) = match portion {
                        Portion::Left => (
                            position.x,
                            &self.content.layout.properties_left.properties[index],
                        ),
                        Portion::Up => (
                            position.y,
                            &self.content.layout.properties_up.properties[index],
                        ),
                        Portion::Right => (
                            position.x,
                            &self.content.layout.properties_right.properties[index],
                        ),
                        Portion::Down => (
                            position.y,
                            &self.content.layout.properties_down.properties[index],
                        ),
                    };
                    let mut diff = position - origin;
                    if diff >= 0.0 {
                        diff = diff.min(property.range.unwrap().max() - property.size);
                    } else {
                        diff = diff.max(property.range.unwrap().min() - property.size);
                    }
                    drag_change = old_diff != diff;
                    state.drag = Some((portion, index, origin, diff, size));
                    if let Some(on_resizing) = self.on_resizing.as_ref() {
                        state.valid_grid = false;
                        shell.publish((on_resizing)(self.id.clone(), portion, index, size + diff));
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if over_horizontal
                    && let Some(scroller) = state.horizontal
                    && let Some(cursor_position) = cursor.position()
                {
                    let grabbed_at =
                        grab_scroller_horizontal(&horizontal.bounds(), &scroller, &cursor_position);
                    state.scroll_x_to(grabbed_at, cursor_position, &horizontal.bounds());
                    state.scroller_grabbed_at_x = Some(grabbed_at);
                    let _ = notify_scroll(state, &self.on_scroll, shell);
                    shell.capture_event();
                } else if over_vertical
                    && let Some(scroller) = state.vertical
                    && let Some(cursor_position) = cursor.position()
                {
                    let grabbed_at =
                        grab_scroller_vertical(&horizontal.bounds(), &scroller, &cursor_position);
                    state.scroll_y_to(grabbed_at, cursor_position, &vertical.bounds());
                    state.scroller_grabbed_at_y = Some(grabbed_at);
                    let _ = notify_scroll(state, &self.on_scroll, shell);
                    shell.capture_event();
                } else if let Some((portion, index, origin)) = state.is_resize_hovered {
                    let size = match portion {
                        Portion::Left => {
                            &self.content.layout.properties_left.properties[index].size
                        }
                        Portion::Up => &self.content.layout.properties_up.properties[index].size,
                        Portion::Right => {
                            &self.content.layout.properties_right.properties[index].size
                        }
                        Portion::Down => {
                            &self.content.layout.properties_down.properties[index].size
                        }
                    };
                    state.drag = Some((portion, index, origin, 0.0, *size));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                if let Some((portion, index, _origin, diff, size)) = state.drag.take()
                    && diff != 0.0
                    && let Some(on_resized) = self.on_resized.as_ref()
                {
                    shell.publish((on_resized)(self.id.clone(), portion, index, size + diff));
                    state.valid_grid = false;
                    shell.request_redraw();
                    shell.capture_event();
                }
                state.scroll_area_touched_at = None;
                state.scroller_grabbed_at_x = None;
                state.scroller_grabbed_at_y = None;
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.keyboard_modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if cursor.position_over(layout.bounds()).is_some() {
                    state.scroll(match *delta {
                        mouse::ScrollDelta::Lines { x, y } => {
                            let is_shift_pressed = state.keyboard_modifiers.shift();

                            // macOS automatically inverts the axes when Shift is pressed
                            let (x, y) = if cfg!(target_os = "macos") && is_shift_pressed {
                                (y, x)
                            } else {
                                (x, y)
                            };

                            let movement = if !is_shift_pressed {
                                Vector::new(x, y)
                            } else {
                                Vector::new(y, x)
                            };

                            // TODO: Configurable speed/friction (?)
                            -movement * 60.0
                        }
                        mouse::ScrollDelta::Pixels { x, y } => -Vector::new(x, y),
                    });
                    let has_scrolled = notify_scroll(state, &self.on_scroll, shell);
                    let in_transaction = state.last_scrolled.is_some();
                    if has_scrolled || in_transaction {
                        shell.capture_event();
                    }
                }
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                let _ = notify_viewport(state, &self.on_scroll, shell);
            }
            _ => {}
        }

        // Do the widget's children (cells)
        if !shell.is_event_captured() {
            // Do the cells' update() if not scrolled previously and not over scrollbars.
            if (state.last_scrolled.is_none()
                || !matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })))
                && !(over_horizontal || over_vertical)
            {
                let translation = state.translation();

                // Up left region
                if cursor.position_over(frozen.bounds()).is_some() {
                    let mut children = frozen.children();
                    for (i, active) in self.content.active_up_left.iter().enumerate() {
                        let layout = children.next().unwrap();
                        if *active {
                            self.content.elements[i].as_widget_mut().update(
                                &mut tree.children[i],
                                event,
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                                &frozen.bounds(),
                            );
                        }
                    }
                }

                // Up right region
                if let Some(position) = cursor.position_over(top.bounds()) {
                    let translation = Vector {
                        y: 0.0,
                        ..translation
                    };
                    let cursor = mouse::Cursor::Available(position + translation);
                    let had_input_method = shell.input_method().is_enabled();
                    let mut children = top.children();
                    for (i, active) in self.content.active_up_right.iter().enumerate() {
                        let layout = children.next().unwrap();
                        if *active {
                            let index = self.content.layout.index_up_right + i;
                            self.content.elements[index].as_widget_mut().update(
                                &mut tree.children[index],
                                event,
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                                &top.bounds(),
                            );
                        }
                    }
                    if !had_input_method {
                        if let InputMethod::Enabled { cursor, .. } = shell.input_method_mut() {
                            *cursor = *cursor - translation;
                        }
                    }
                }

                // Down left region
                if let Some(position) = cursor.position_over(left.bounds()) {
                    let translation = Vector {
                        x: 0.0,
                        ..translation
                    };
                    let cursor = mouse::Cursor::Available(position + translation);
                    let had_input_method = shell.input_method().is_enabled();
                    let mut children = left.children();
                    for (i, active) in self.content.active_down_left.iter().enumerate() {
                        let layout = children.next().unwrap();
                        if *active {
                            let index = self.content.layout.index_down_left + i;
                            self.content.elements[index].as_widget_mut().update(
                                &mut tree.children[index],
                                event,
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                                &left.bounds(),
                            );
                        }
                    }
                    if !had_input_method {
                        if let InputMethod::Enabled { cursor, .. } = shell.input_method_mut() {
                            *cursor = *cursor - translation;
                        }
                    }
                }

                // Down right region
                if let Some(position) = cursor.position_over(both.bounds()) {
                    let cursor = mouse::Cursor::Available(position + translation);
                    let had_input_method = shell.input_method().is_enabled();
                    let mut children = both.children();
                    for (i, active) in self.content.active_down_right.iter().enumerate() {
                        let layout = children.next().unwrap();
                        if *active {
                            let index = self.content.layout.index_down_right + i;
                            self.content.elements[index].as_widget_mut().update(
                                &mut tree.children[index],
                                event,
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                                &both.bounds(),
                            );
                        }
                    }
                    if !had_input_method {
                        if let InputMethod::Enabled { cursor, .. } = shell.input_method_mut() {
                            *cursor = *cursor - translation;
                        }
                    }
                }
            }
        }

        // Update status
        let status =
            if state.scroller_grabbed_at_y.is_some() || state.scroller_grabbed_at_x.is_some() {
                ScrollerStatus::Dragged {
                    is_x_dragged: state.scroller_grabbed_at_x.is_some(),
                    is_y_dragged: state.scroller_grabbed_at_y.is_some(),
                }
            } else if cursor.position_over(layout.bounds()).is_some() {
                ScrollerStatus::Hovered {
                    is_x_hovered: over_horizontal,
                    is_y_hovered: over_vertical,
                }
            } else {
                ScrollerStatus::NoAction
            };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.last_status = Some(status);
        }

        if last_offsets != (state.offset_x, state.offset_y)
            || self
                .last_status
                .is_some_and(|last_status| last_status != status)
            || drag_change
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let (_viewport, frozen, top, left, both, horizontal, vertical) = layout_areas(&layout);
        let mut result = mouse::Interaction::None;

        // Scrollbars
        if cursor.is_over(horizontal.bounds()) || cursor.is_over(vertical.bounds()) {
            return result;
        }

        // Grid lines
        if let Some(portion) = if let Some((portion, _index, _origin)) = &state.is_resize_hovered {
            Some(portion)
        } else if let Some((portion, _index, _origin, _diff, _size)) = &state.drag {
            Some(portion)
        } else {
            None
        } {
            result = match portion {
                Portion::Left | Portion::Right => mouse::Interaction::ResizingHorizontally,
                Portion::Up | Portion::Down => mouse::Interaction::ResizingVertically,
            };
        }

        // Correct cursor position due to scrolling.
        let translation = state.translation();
        let cursor = if let Some(point) = cursor.position_over(frozen.bounds()) {
            mouse::Cursor::Available(point)
        } else if let Some(point) = cursor.position_over(top.bounds()) {
            mouse::Cursor::Available(
                point
                    + Vector {
                        y: 0.0,
                        ..translation
                    },
            )
        } else if let Some(point) = cursor.position_over(left.bounds()) {
            mouse::Cursor::Available(
                point
                    + Vector {
                        x: 0.0,
                        ..translation
                    },
            )
        } else if let Some(point) = cursor.position_over(both.bounds()) {
            mouse::Cursor::Available(point + translation)
        } else {
            // This covers the scrollbars gaps
            mouse::Cursor::Unavailable
        };

        // Cells
        if let Some(clipped_viewport) = frozen.bounds().intersection(viewport) {
            let mut children = frozen.children();
            for (i, active) in self.content.active_up_left.iter().enumerate() {
                let layout = children.next().unwrap();
                if *active {
                    result = result.max(self.content.elements[i].as_widget().mouse_interaction(
                        &tree.children[i],
                        layout,
                        cursor,
                        &clipped_viewport,
                        renderer,
                    ));
                }
            }
        }
        if let Some(clipped_viewport) = top.bounds().intersection(viewport) {
            let mut children = top.children();
            for (i, active) in self.content.active_up_right.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_up_right + i;
                if *active {
                    result =
                        result.max(self.content.elements[index].as_widget().mouse_interaction(
                            &tree.children[index],
                            layout,
                            cursor,
                            &Rectangle {
                                y: clipped_viewport.y,
                                x: clipped_viewport.x + translation.x,
                                ..clipped_viewport
                            },
                            renderer,
                        ));
                }
            }
        }
        if let Some(clipped_viewport) = left.bounds().intersection(viewport) {
            let mut children = left.children();
            for (i, active) in self.content.active_down_left.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_down_left + i;
                if *active {
                    result =
                        result.max(self.content.elements[index].as_widget().mouse_interaction(
                            &tree.children[index],
                            layout,
                            cursor,
                            &Rectangle {
                                y: clipped_viewport.y + translation.y,
                                x: clipped_viewport.x,
                                ..clipped_viewport
                            },
                            renderer,
                        ));
                }
            }
        }
        if let Some(clipped_viewport) = both.bounds().intersection(viewport) {
            let mut children = both.children();
            for (i, active) in self.content.active_down_right.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_down_right + i;
                if *active {
                    result =
                        result.max(self.content.elements[index].as_widget().mouse_interaction(
                            &tree.children[index],
                            layout,
                            cursor,
                            &Rectangle {
                                y: clipped_viewport.y + translation.y,
                                x: clipped_viewport.x + translation.x,
                                ..clipped_viewport
                            },
                            renderer,
                        ));
                }
            }
        }
        result
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if !layout.bounds().intersects(viewport) {
            return;
        }
        let state = tree.state.downcast_ref::<State>();
        let (viewport_layout, frozen, top, left, both, horizontal, vertical) =
            layout_areas(&layout);
        let viewport_bounds = viewport_layout.bounds();
        let bounds = layout.bounds();
        let widget_style = theme.style(&self.class);
        let translation = state.translation();
        let height = viewport_bounds.height.min(state.total.height);
        let width = viewport_bounds.width.min(state.total.width);

        // Handle any styling overrides.
        let background = self
            .style_options
            .background
            .unwrap_or(widget_style.background);
        let grid_line = self
            .style_options
            .grid_line
            .unwrap_or(widget_style.grid_line);
        let page_break = self
            .style_options
            .page_break
            .unwrap_or(widget_style.page_break);
        let scrollbar = self
            .style_options
            .scrollbar
            .unwrap_or(widget_style.scrollbar);
        let rail = self.style_options.rail.unwrap_or(widget_style.rail);
        let rail_ends = self
            .style_options
            .rail_ends
            .unwrap_or(widget_style.rail_ends);
        let scroller_color = self.style_options.scroller.unwrap_or(widget_style.scroller);
        let scroller_ends = self
            .style_options
            .scroller_ends
            .unwrap_or(widget_style.scroller_ends);
        let scroller_hover = self
            .style_options
            .scroller_hover
            .unwrap_or(widget_style.scroller_hover);

        // Render the background for viewport.
        renderer.start_layer(bounds);
        renderer.fill_quad(
            renderer::Quad {
                bounds: viewport_bounds,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            },
            Background::Color(background),
        );
        renderer.end_layer();

        // Render the cells' content.
        renderer.start_layer(bounds);
        if let Some(clipped_viewport) = frozen.bounds().intersection(viewport) {
            let mut children = frozen.children();
            for (i, _) in self.content.active_up_left.iter().enumerate() {
                let layout = children.next().unwrap();
                self.content.elements[i].as_widget().draw(
                    &tree.children[i],
                    renderer,
                    theme,
                    style,
                    layout,
                    cursor,
                    &clipped_viewport,
                );
            }
        }
        if let Some(clipped_viewport) = top.bounds().intersection(viewport) {
            let mut children = top.children();
            for (i, _) in self.content.active_up_right.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_up_right + i;
                renderer.with_layer(clipped_viewport, |renderer| {
                    renderer.with_translation(Vector::new(-translation.x, 0.0), |renderer| {
                        self.content.elements[index].as_widget().draw(
                            &tree.children[index],
                            renderer,
                            theme,
                            style,
                            layout,
                            cursor,
                            &Rectangle {
                                y: clipped_viewport.y,
                                x: clipped_viewport.x + translation.x,
                                ..clipped_viewport
                            },
                        );
                    })
                })
            }
        }
        if let Some(clipped_viewport) = left.bounds().intersection(viewport) {
            let mut children = left.children();
            for (i, _) in self.content.active_down_left.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_down_left + i;
                renderer.with_layer(clipped_viewport, |renderer| {
                    renderer.with_translation(Vector::new(0.0, -translation.y), |renderer| {
                        self.content.elements[index].as_widget().draw(
                            &tree.children[index],
                            renderer,
                            theme,
                            style,
                            layout,
                            cursor,
                            &Rectangle {
                                y: clipped_viewport.y + translation.y,
                                x: clipped_viewport.x,
                                ..clipped_viewport
                            },
                        );
                    })
                })
            }
        }
        if let Some(clipped_viewport) = both.bounds().intersection(viewport) {
            let mut children = both.children();
            for (i, _) in self.content.active_down_right.iter().enumerate() {
                let layout = children.next().unwrap();
                let index = self.content.layout.index_down_right + i;
                renderer.with_layer(clipped_viewport, |renderer| {
                    renderer.with_translation(
                        Vector::new(-translation.x, -translation.y),
                        |renderer| {
                            self.content.elements[index].as_widget().draw(
                                &tree.children[index],
                                renderer,
                                theme,
                                style,
                                layout,
                                cursor,
                                &Rectangle {
                                    y: clipped_viewport.y + translation.y,
                                    x: clipped_viewport.x + translation.x,
                                    ..clipped_viewport
                                },
                            );
                        },
                    )
                })
            }
        }
        renderer.end_layer();

        // Render cell dividers.
        if self.display_grid_lines {
            renderer.start_layer(bounds);
            let half = self.grid_line_width / 2.0;
            for (property, offset) in self
                .content
                .layout
                .properties_left
                .properties
                .iter()
                .zip(&state.offsets_left)
            {
                let x = *offset + property.size - half;
                if x <= frozen.bounds().width {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: frozen.bounds().x + x,
                                y: frozen.bounds().y,
                                width: self.grid_line_width.min(frozen.bounds().width - x),
                                height,
                            },
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: false,
                        },
                        Background::Color(grid_line),
                    );
                }
            }
            if !self.content.layout.properties_right.is_empty() {
                let shift = half + translation.x;
                for (property, offset) in self
                    .content
                    .layout
                    .properties_right
                    .properties
                    .iter()
                    .zip(&state.offsets_right)
                {
                    let x = *offset + property.size - shift;
                    if x + self.grid_line_width >= 0.0 && x <= top.bounds().width {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    x: top.bounds().x + x.max(0.0),
                                    y: top.bounds().y,
                                    width: self.grid_line_width.min(top.bounds().width - x),
                                    height,
                                },
                                border: Border::default(),
                                shadow: Shadow::default(),
                                snap: false,
                            },
                            Background::Color(grid_line),
                        );
                    }
                }
            }
            for (property, offset) in self
                .content
                .layout
                .properties_up
                .properties
                .iter()
                .zip(&state.offsets_up)
            {
                let y = *offset + property.size - half;
                if y <= frozen.bounds().height {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: frozen.bounds().x,
                                y: frozen.bounds().y + y,
                                width,
                                height: self.grid_line_width.min(frozen.bounds().height - y),
                            },
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: false,
                        },
                        Background::Color(grid_line),
                    );
                }
            }
            if !self.content.layout.properties_down.is_empty() {
                let shift = half + translation.y;
                for (property, offset) in self
                    .content
                    .layout
                    .properties_down
                    .properties
                    .iter()
                    .zip(&state.offsets_down)
                {
                    let y = *offset + property.size - shift;
                    if y + self.grid_line_width >= 0.0 && y <= left.bounds().height {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    x: left.bounds().x,
                                    y: left.bounds().y + y.max(0.0),
                                    width,
                                    height: self.grid_line_width.min(left.bounds().height - y),
                                },
                                border: Border::default(),
                                shadow: Shadow::default(),
                                snap: false,
                            },
                            Background::Color(grid_line),
                        );
                    }
                }
            }
            renderer.end_layer();
        }

        // Page breaks indicators
        renderer.start_layer(bounds);
        let half = self.page_indicator_width / 2.0;
        for page in &state.pages_left {
            let x = (page - half).max(0.0);
            if x <= frozen.bounds().width {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: frozen.bounds().x + x,
                            y: frozen.bounds().y,
                            width: self.page_indicator_width.min(frozen.bounds().width - x),
                            height,
                        },
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    },
                    Background::Color(page_break),
                );
            }
        }
        if !self.content.layout.properties_right.is_empty() {
            let shift = half + translation.x;
            for page in &state.pages_right {
                let x = page - shift;
                if x + self.page_indicator_width >= 0.0 && x <= top.bounds().width {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: top.bounds().x + x.max(0.0),
                                y: top.bounds().y,
                                width: self.page_indicator_width.min(top.bounds().width - x),
                                height,
                            },
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: false,
                        },
                        Background::Color(page_break),
                    );
                }
            }
        }
        for page in &state.pages_up {
            let y = (page - half).max(0.0);
            if y <= frozen.bounds().height {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: frozen.bounds().x,
                            y: frozen.bounds().y + y,
                            width,
                            height: self.page_indicator_width.min(frozen.bounds().height - y),
                        },
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    },
                    Background::Color(page_break),
                );
            }
        }
        if !self.content.layout.properties_down.is_empty() {
            let shift = half + translation.y;
            for page in &state.pages_down {
                let y = page - shift;
                if y + self.page_indicator_width >= 0.0 && y <= left.bounds().height {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: top.bounds().x,
                                y: top.bounds().y + y.max(0.0),
                                width,
                                height: self.page_indicator_width.min(left.bounds().height - y),
                            },
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: false,
                        },
                        Background::Color(page_break),
                    );
                }
            }
        }
        renderer.end_layer();

        // Render the scrollbars.
        if viewport_bounds.width > 0.0 && viewport_bounds.height > 0.0 {
            renderer.start_layer(bounds);
            let rail_border = match rail_ends {
                EndStyle::BluntCorners(radius) => Border {
                    radius: Radius::new(radius.min(self.scrollbar.width() / 2.0)),
                    ..Border::default()
                },
                EndStyle::Round => Border {
                    radius: Radius::new(self.scrollbar.width() / 2.0),
                    ..Border::default()
                },
                EndStyle::Sharp => Border::default(),
            };
            let scroller_border = match scroller_ends {
                EndStyle::BluntCorners(radius) => Border {
                    radius: Radius::new(radius.min(self.scrollbar.scroller_width() / 2.0)),
                    ..Border::default()
                },
                EndStyle::Round => Border {
                    radius: Radius::new(self.scrollbar.scroller_width() / 2.0),
                    ..Border::default()
                },
                EndStyle::Sharp => Border::default(),
            };

            if horizontal.bounds().width > 0.0 {
                // Scrollbar area background
                if bounds.height != viewport_bounds.height {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: bounds.x,
                                y: horizontal.bounds().y,
                                width: bounds.width,
                                height: horizontal.bounds().height,
                            },
                            ..renderer::Quad::default()
                        },
                        scrollbar,
                    );
                }

                // Render the scrollbar rail
                if self.scrollbar_rail {
                    let rail_x = horizontal.child(0);
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: rail_x.bounds(),
                            border: rail_border,
                            ..renderer::Quad::default()
                        },
                        rail,
                    );
                }

                // Render the scroller
                if let Some(scroller) = state.horizontal {
                    let diff = state.scrollbar_total_width - scroller.size.height;
                    let y = horizontal.bounds().y
                        + if diff <= 0.0 {
                            diff
                        } else {
                            horizontal.bounds().height - scroller.size.height
                        };
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: horizontal.bounds().x + scroller.position,
                                y,
                                width: scroller.size.width,
                                height: scroller.size.height,
                            },
                            border: scroller_border,
                            ..renderer::Quad::default()
                        },
                        if let Some(status) = self.last_status {
                            match status {
                                ScrollerStatus::Hovered { is_x_hovered, .. } => {
                                    if is_x_hovered {
                                        scroller_hover
                                    } else {
                                        scroller_color
                                    }
                                }
                                ScrollerStatus::Dragged { is_x_dragged, .. } => {
                                    if is_x_dragged {
                                        scroller_hover
                                    } else {
                                        scroller_color
                                    }
                                }
                                _ => scroller_color,
                            }
                        } else {
                            scroller_color
                        },
                    );
                }
            }
            if vertical.bounds().height > 0.0 {
                // Scrollbar area background
                if bounds.width != viewport_bounds.width {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: vertical.bounds().x,
                                y: bounds.y,
                                width: vertical.bounds().width,
                                height: bounds.height,
                            },
                            ..renderer::Quad::default()
                        },
                        scrollbar,
                    );
                }

                // Render the scrollbar rail
                if self.scrollbar_rail {
                    let rail_y = vertical.child(0);
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: rail_y.bounds(),
                            border: rail_border,
                            ..renderer::Quad::default()
                        },
                        rail,
                    );
                }

                // Render the scroller
                if let Some(scroller) = state.vertical {
                    let diff = state.scrollbar_total_width - scroller.size.width;
                    let x = vertical.bounds().x
                        + if diff <= 0.0 {
                            diff
                        } else {
                            vertical.bounds().width - scroller.size.width
                        };
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                y: vertical.bounds().y + scroller.position,
                                x,
                                width: scroller.size.width,
                                height: scroller.size.height,
                            },
                            border: scroller_border,
                            ..renderer::Quad::default()
                        },
                        if let Some(status) = self.last_status {
                            match status {
                                ScrollerStatus::Hovered { is_y_hovered, .. } => {
                                    if is_y_hovered {
                                        scroller_hover
                                    } else {
                                        scroller_color
                                    }
                                }
                                ScrollerStatus::Dragged { is_y_dragged, .. } => {
                                    if is_y_dragged {
                                        scroller_hover
                                    } else {
                                        scroller_color
                                    }
                                }
                                _ => scroller_color,
                            }
                        } else {
                            scroller_color
                        },
                    );
                }
            }
            if state.scrollbars_gap && self.display_gap {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bounds.x + bounds.width - state.scrollbar_total_width,
                            y: bounds.y + bounds.height - state.scrollbar_total_width,
                            width: state.scrollbar_total_width,
                            height: state.scrollbar_total_width,
                        },
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    },
                    Background::Color(background),
                );
            }
            renderer.end_layer();
        }
    }

    // Currently this widget does not support overlays of cells' children.
    // Need to figure out how to collect children overlays.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        let (viewport_layout, _frozen, _top, _left, _both, _horizontal, _vertical) =
            layout_areas(&layout);
        if self.on_resizing.is_none()
            && let Some(grab) = state.drag
        {
            let viewport_bounds = viewport_layout.bounds();
            let height = if self.guideline_full_length {
                viewport_bounds.height
            } else {
                viewport_bounds.height.min(state.total.height)
            };
            let width = if self.guideline_full_length {
                viewport_bounds.width
            } else {
                viewport_bounds.width.min(state.total.width)
            };
            let resizing = Some(overlay::Element::new(Box::new(Overlay {
                viewport: Rectangle {
                    width,
                    height,
                    ..viewport_bounds
                },
                grab,
                class: &self.class,
                stippled: self.guideline_stippled,
                color: self.style_options.resizing,
            })));
            Some(overlay::Group::with_children(vec![resizing.unwrap()]).overlay())
        } else {
            None
        }
    }
}

impl<'a, Message, Theme, Renderer> From<CellGrid<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: renderer::Renderer + 'a,
    Theme: Catalog + 'a,
{
    fn from(
        cell_grid: CellGrid<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer> {
        Element::new(cell_grid)
    }
}

//
// ----- Viewport
//

/// The current [`Viewport`] of the [`CellGrid`].
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    /// Current offset in horizontal direction.
    offset_x: Offset,
    /// Current offset in vertical direction.
    offset_y: Offset,
    /// The maximum travel lengths, which are the maximum values the offsets can
    /// have.
    travel: Size,
    /// Scrolling viewport size.
    viewport: Size,
}

impl Viewport {
    /// Returns the [`AbsoluteOffset`] of the current [`Viewport`].
    pub fn absolute_offset(&self) -> AbsoluteOffset {
        AbsoluteOffset {
            x: self.offset_x.absolute(self.travel.width),
            y: self.offset_y.absolute(self.travel.height),
        }
    }

    /// Returns the [`RelativeOffset`] of the current [`Viewport`].
    pub fn relative_offset(&self) -> RelativeOffset {
        let AbsoluteOffset { x, y } = self.absolute_offset();

        RelativeOffset {
            x: x / self.travel.width,
            y: y / self.travel.height,
        }
    }

    /// Returns the travel size of the current [`Viewport`].
    pub fn travel(&self) -> Size {
        self.travel
    }

    /// Returns the size of the scrolling viewport.
    pub fn viewport(&self) -> Size {
        self.viewport
    }
}

//
// ----- Private section
//

fn layout_areas<'a>(
    layout: &Layout<'a>,
) -> (
    Layout<'a>,
    Layout<'a>,
    Layout<'a>,
    Layout<'a>,
    Layout<'a>,
    Layout<'a>,
    Layout<'a>,
) {
    let viewport = layout.child(0);
    let frozen = viewport.child(0);
    let top = viewport.child(1);
    let left = viewport.child(2);
    let both = viewport.child(3);
    let scrollbars = layout.child(1);
    let horizontal = scrollbars.child(0);
    let vertical = scrollbars.child(1);
    (viewport, frozen, top, left, both, horizontal, vertical)
}

// Grab position on the horizontal scroller as percentage.
fn grab_scroller_horizontal(
    scrollbar: &Rectangle,
    scroller: &Scroller,
    cursor_position: &Point,
) -> f32 {
    let x = cursor_position.x - scrollbar.x - scroller.position;
    if 0.0 < x && x < scroller.size.width {
        x / scroller.size.width
    } else {
        0.5 // Middle of the scroller
    }
}

// Grab position on the vertical scroller as percentage.
fn grab_scroller_vertical(
    scrollbar: &Rectangle,
    scroller: &Scroller,
    cursor_position: &Point,
) -> f32 {
    let y = cursor_position.y - scrollbar.y - scroller.position;
    if 0.0 < y && y < scroller.size.width {
        y / scroller.size.width
    } else {
        0.5 // Middle of the scroller
    }
}

fn notify_scroll<Message>(
    state: &mut State,
    on_scroll: &Option<Box<dyn Fn(Viewport) -> Message + '_>>,
    shell: &mut Shell<'_, Message>,
) -> bool {
    if notify_viewport(state, on_scroll, shell) {
        state.last_scrolled = Some(Instant::now());
        true
    } else {
        false
    }
}

fn notify_viewport<Message>(
    state: &mut State,
    on_scroll: &Option<Box<dyn Fn(Viewport) -> Message + '_>>,
    shell: &mut Shell<'_, Message>,
) -> bool {
    if state.scrollable.width <= state.down_right.width
        && state.scrollable.height <= state.down_right.height
    {
        return false;
    }
    let viewport = Viewport {
        offset_x: state.offset_x,
        offset_y: state.offset_y,
        travel: Size {
            width: if let Some(scroller) = state.horizontal {
                scroller.offset_max
            } else {
                0.0
            },
            height: if let Some(scroller) = state.vertical {
                scroller.offset_max
            } else {
                0.0
            },
        },
        viewport: state.scrollable,
    };

    // Don't publish redundant viewports to shell
    if let Some(last_notified) = state.last_notified {
        let last_relative_offset = last_notified.relative_offset();
        let current_relative_offset = viewport.relative_offset();
        let last_absolute_offset = last_notified.absolute_offset();
        let current_absolute_offset = viewport.absolute_offset();
        let unchanged =
            |a: f32, b: f32| (a - b).abs() <= f32::EPSILON || (a.is_nan() && b.is_nan());
        if unchanged(last_relative_offset.x, current_relative_offset.x)
            && unchanged(last_relative_offset.y, current_relative_offset.y)
            && unchanged(last_absolute_offset.x, current_absolute_offset.x)
            && unchanged(last_absolute_offset.y, current_absolute_offset.y)
        {
            return false;
        }
    }

    state.last_notified = Some(viewport);
    if let Some(on_scroll) = on_scroll {
        shell.publish(on_scroll(viewport));
    }
    true
}

//
// ----- Overlay
//

struct Overlay<'a, 'b, Theme>
where
    Theme: Catalog,
{
    viewport: Rectangle,
    grab: (Portion, usize, f32, f32, f32),
    class: &'b Theme::Class<'a>,
    stippled: bool,
    color: Option<Color>,
}

impl<Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer> for Overlay<'_, '_, Theme>
where
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
    fn layout(&mut self, _renderer: &Renderer, _bounds: Size) -> layout::Node {
        let mut children = Vec::<Node>::new();
        let (portion, _index, origin, diff, _size) = self.grab;
        match portion {
            Portion::Left | Portion::Right => {
                children.push(
                    Node::new(Size {
                        width: 1.0,
                        height: self.viewport.height,
                    })
                    .move_to(Point::new(origin + diff, self.viewport.y)),
                );
            }
            Portion::Up | Portion::Down => {
                children.push(
                    Node::new(Size {
                        width: self.viewport.width,
                        height: 1.0,
                    })
                    .move_to(Point::new(self.viewport.x, origin + diff)),
                );
            }
        }
        layout::Node::with_children(self.viewport.size(), children)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _inherited_style: &renderer::Style,
        layout: Layout<'_>,
        _cursor_position: mouse::Cursor,
    ) {
        let style = theme.style(&self.class);
        let background = Color::TRANSPARENT;
        let border = Border {
            color: self.color.unwrap_or(style.resizing),
            width: 1.0,
            radius: Radius::new(0),
        };
        let shadow = Shadow::default();
        let snap = false;
        let bounds = layout.children().next().unwrap().bounds();
        if self.stippled {
            let (portion, _index, _origin, _diff, _size) = self.grab;
            match portion {
                Portion::Left | Portion::Right => {
                    let mut y = bounds.y;
                    let end = y + bounds.height;
                    while y < end {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    y,
                                    height: 2.0,
                                    ..bounds
                                },
                                border,
                                shadow,
                                snap,
                            },
                            background,
                        );
                        y += 4.0;
                    }
                }
                Portion::Up | Portion::Down => {
                    let mut x = bounds.x;
                    let end = x + bounds.width;
                    while x < end {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    x,
                                    width: 2.0,
                                    ..bounds
                                },
                                border,
                                shadow,
                                snap,
                            },
                            background,
                        );
                        x += 4.0;
                    }
                }
            }
        } else {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border,
                    shadow,
                    snap,
                },
                background,
            );
        }
    }
}

//
// ----- Offset
//

#[derive(Debug, Clone, Copy, PartialEq)]
enum Offset {
    Absolute(f32),
    Relative(f32),
}

impl Offset {
    // Ensure that the offset is within the valid range of 0.0 and the provided
    // maximum.
    fn absolute(self, offset_max: f32) -> f32 {
        match self {
            Offset::Absolute(absolute) => absolute.clamp(0.0, offset_max),
            Offset::Relative(percentage) => percentage.clamp(0.0, 1.0) * offset_max,
        }
    }
}

//
// ----- State
//

#[derive(Debug, Clone)]
struct State {
    valid_grid: bool,
    initial_offset: bool,

    // Content
    offsets_up: Vec<f32>,
    offsets_down: Vec<f32>,
    offsets_left: Vec<f32>,
    offsets_right: Vec<f32>,
    pages_up: Vec<f32>,
    pages_down: Vec<f32>,
    pages_left: Vec<f32>,
    pages_right: Vec<f32>,
    corner: Size,
    total: Size,      // Total content size including the labels.
    scrollable: Size, // Copy of content.layout.scrolling_size for state functions.

    // Layout
    nodes_up_left: Vec<Node>,
    nodes_up_right: Vec<Node>,
    nodes_down_left: Vec<Node>,
    nodes_down_right: Vec<Node>,
    widget: Size,   // The size of the widget.
    viewport: Size, // The size of the enclosing viewports: frozen, top, left, both.
    up_left: Size,
    up_right: Size,
    down_left: Size,
    down_right: Size,
    ratio_content_viewport_x: f32,
    ratio_content_viewport_y: f32,

    // Scrollbars
    scrollbar_width: f32,       // The rail width plus side margins
    scrollbar_total_width: f32, // The scrollbar_width plus spacing (if any)
    scrollbars_gap: bool,
    horizontal: Option<Scroller>,
    vertical: Option<Scroller>,
    scroll_area_touched_at: Option<Point>,
    offset_y: Offset, // Scroller position on scrollbar
    scroller_grabbed_at_y: Option<f32>,
    offset_x: Offset, // Scroller position on scrollbar
    scroller_grabbed_at_x: Option<f32>,
    keyboard_modifiers: keyboard::Modifiers,
    last_notified: Option<Viewport>,
    last_scrolled: Option<Instant>,

    // Resizing

    // Portion: the portion which has the resize hovered
    // usize: column/row number
    // f32: origin
    is_resize_hovered: Option<(Portion, usize, f32)>,
    // Portion: the portion which has the resize drag
    // usize: column/row number
    // f32: origin
    // f32: change from origin
    // f32: original size of property
    drag: Option<(Portion, usize, f32, f32, f32)>,
}

impl State {
    fn new() -> Self {
        Self {
            valid_grid: false,
            initial_offset: true,

            // Content
            offsets_up: Vec::new(),
            offsets_down: Vec::new(),
            offsets_left: Vec::new(),
            offsets_right: Vec::new(),
            pages_up: Vec::new(),
            pages_down: Vec::new(),
            pages_left: Vec::new(),
            pages_right: Vec::new(),
            corner: Size::ZERO,
            total: Size::ZERO,
            scrollable: Size::ZERO,

            // Layout
            nodes_up_left: Vec::with_capacity(0),
            nodes_up_right: Vec::with_capacity(0),
            nodes_down_left: Vec::with_capacity(0),
            nodes_down_right: Vec::with_capacity(0),
            widget: Size::ZERO,
            viewport: Size::ZERO,
            up_left: Size::ZERO,
            up_right: Size::ZERO,
            down_left: Size::ZERO,
            down_right: Size::ZERO,
            ratio_content_viewport_x: 0.0,
            ratio_content_viewport_y: 0.0,

            // Scrollbars
            scrollbar_width: 0.0,
            scrollbar_total_width: 0.0,
            scrollbars_gap: false,
            horizontal: None,
            vertical: None,
            scroll_area_touched_at: None,
            offset_y: Offset::Absolute(0.0),
            scroller_grabbed_at_y: None,
            offset_x: Offset::Absolute(0.0),
            scroller_grabbed_at_x: None,
            keyboard_modifiers: keyboard::Modifiers::default(),
            last_notified: None,
            last_scrolled: None,

            // Resizing
            is_resize_hovered: None,
            drag: None,
        }
    }

    //
    // ----- Translations
    //

    /// Returns the scrolling translation of the [`State`] for the widget's
    /// 3 areas, if there the scroller is present, else 0.0.
    fn translation(&self) -> Vector {
        Vector::new(
            if let Some(scroller) = self.horizontal {
                self.offset_x.absolute(scroller.offset_max).round()
            } else {
                0.0
            },
            if let Some(scroller) = self.vertical {
                self.offset_y.absolute(scroller.offset_max).round()
            } else {
                0.0
            },
        )
    }

    //
    // ----- Scrolling
    //

    /// Apply a scrolling offset to the current [`State`], given the bounds of
    /// the [`Scrollable`] and its contents.
    pub fn scroll(&mut self, delta: Vector<f32>) {
        if let Some(scroller) = self.horizontal {
            self.offset_x = Offset::Absolute(self.offset_x.absolute(scroller.offset_max) + delta.x);
        }
        if let Some(scroller) = self.vertical {
            self.offset_y = Offset::Absolute(self.offset_y.absolute(scroller.offset_max) + delta.y);
        }
        self.update_scrollers();
    }

    /// Scrolls the [`Scrollable`] to a relative amount along the x axis.
    ///
    /// `0.0` represents scrollbar at the beginning, while `1.0` represents
    /// scrollbar at the end.
    fn scroll_x_to(
        &mut self,
        grabbed_at: f32,
        cursor_position: Point,
        scrollbar_bounds: &Rectangle,
    ) {
        self.offset_x = Offset::Relative(if let Some(scroller) = self.horizontal {
            (cursor_position.x - scrollbar_bounds.x - scroller.size.width * grabbed_at)
                / (scrollbar_bounds.width - scroller.size.width)
        } else {
            0.0
        });
        self.update_scrollers();
        //self.unsnap(bounds, content_bounds);// use state content bounds using total_size.
    }

    /// Scrolls the [`Scrollable`] to a relative amount along the y axis.
    ///
    /// `0.0` represents scrollbar at the beginning, while `1.0` represents
    /// scrollbar at the end.
    fn scroll_y_to(&mut self, grabbed_at: f32, cursor_position: Point, scrollbar: &Rectangle) {
        self.offset_y = Offset::Relative(if let Some(scroller) = self.vertical {
            (cursor_position.y - scrollbar.y - scroller.size.height * grabbed_at)
                / (scrollbar.height - scroller.size.height)
        } else {
            0.0
        });
        self.update_scrollers();
        //self.unsnap(bounds, content_bounds);// use state content bounds using total_size.
    }

    /// Scroll to the provided [`AbsoluteOffset`].
    pub fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        let AbsoluteOffset { x, y } = offset;
        if let Some(x) = x
            && self.horizontal.is_some()
        {
            self.offset_x = Offset::Absolute(x);
        }
        if let Some(y) = y
            && self.vertical.is_some()
        {
            self.offset_y = Offset::Absolute(y);
        }
        self.update_scrollers();
    }

    // Just updates the scrollers' start position relative to scrollbar.
    fn update_scrollers(&mut self) {
        if let Some(scroller) = self.horizontal.as_mut() {
            scroller.position =
                self.offset_x.absolute(scroller.offset_max) / scroller.offset_max * scroller.travel;
        }
        if let Some(scroller) = self.vertical.as_mut() {
            scroller.position =
                self.offset_y.absolute(scroller.offset_max) / scroller.offset_max * scroller.travel;
        }
    }
}

impl operation::Scrollable for State {
    fn snap_to(&mut self, _offset: RelativeOffset<Option<f32>>) {
        //State::snap_to(self, offset);
    }

    fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        State::scroll_to(self, offset);
    }

    fn scroll_by(
        &mut self,
        _offset: AbsoluteOffset,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
    ) {
        //State::scroll_by(self, offset, bounds, content_bounds);
    }
}

//
// ----- Scroller
//

#[derive(Debug, Clone, Copy)]
struct Scroller {
    // Scroller size.
    size: Size,
    // Maximum travel distance of scroller.
    travel: f32,
    // Scroller position on the rail.
    position: f32,
    // Maximum offset in content.
    offset_max: f32,
}
