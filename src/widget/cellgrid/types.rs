// This file is part of `iced_rizzen` project. For the terms of use, please see the file
// called `LICENSE-BSD-3-Clause` at the top level of the `iced_rizzen` project's Git repository.

//! The cell grid widget types.

#[doc(inline)]
#[allow(unused_imports)]
use super::{
    cellgrid::CellGrid,
    content::{ContentLayout, ContentLayoutBuilder},
};
use crate::{
    core::{Pixels, Size, widget::Id},
    new_core::range::Range,
};
use iced_widget::core::widget::operation::scrollable::AbsoluteOffset;

//
// ----- ContentSize
//

/// The size of the content, which can be the total content size or a portion.
#[derive(Debug, Clone)]
pub struct ContentSize {
    /// The size in pixels.
    pub pixels: Size,
    /// The number of columns.
    pub columns: usize,
    /// The number of rows.
    pub rows: usize,
}

impl ContentSize {
    /// Create a [`ContentSize`] of zero size.
    pub const ZERO: ContentSize = ContentSize {
        pixels: Size::ZERO,
        columns: 0,
        rows: 0,
    };
}

//
// ----- PropertyMinimal
//

/// Contains the minimal properties of a column or row, that are required by the
/// helper builder struct [`ContentLayoutBuilder`] to construct the
/// [`ContentLayout`] struct, which [`CellGrid`] widget requires when instance
/// is created.
///
/// The `ContentLayout` contains the [`Property`] structs of only the visible
/// columns and rows within a portion of the content.
#[derive(Debug, Clone)]
pub struct PropertyMinimal {
    /// The current size of the column or row.
    pub size: f32,

    /// If allowed to resize, the new size must be within this specified range.
    ///
    /// `None` indicates resizing is not allowed.
    /// `Some(Range)` indicates resizing is allowed using the specified range.
    pub range: Option<Range>,

    /// Indicates if the column or row is currently hidden.
    ///
    /// `true` means column or row is hidden.
    pub hidden: bool,
}

impl PropertyMinimal {
    /// Create a new property for a column or row, and ensuring the size is within
    /// the optional size range.
    pub fn new(mut size: f32, range: Option<Range>, hidden: bool) -> Self {
        if let Some(range) = range {
            size = size.max(range.min()).min(range.max());
        }
        Self {
            size,
            range,
            hidden,
        }
    }
}

//
// ----- Property
//

/// Properties of a column or row. The `offset`, the `size`, and the `range`
/// values are the horizontal for column properties, while vertical for row
/// properties.
///
/// Note: The `size` and the `range` are simply copies from the `PropertyMinimal`
/// vector, in order to avoid excessive lifetime and borrow checker issues. The
/// cost of copying is minor, as the `PortionProperties` only contains a small
/// portion of properties at a time, typically 30-100 columns or rows.
#[derive(Debug, Clone)]
pub struct Property {
    /// The offset to column or row relative to the visible content.
    pub offset: f32,
    /// The index into the minimal properties vector of columns or rows.
    pub index: usize,
    /// The current size of the column or row.
    pub size: f32,
    /// The resize range, if resizing is allowed.
    pub range: Option<Range>,
}

//
// ----- Portion
//

/// A simply enum to indicate the portion of the properties.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Portion {
    /// Columns in the left direction.
    Left,
    /// Columns in the right direction.
    Right,
    /// Rows in the up direction.
    Up,
    /// Rows in the down direction.
    Down,
}

//
// ----- PortionProperties
//

/// Contains a portion of the column or row properties.
#[derive(Debug, Clone)]
pub struct PortionProperties {
    /// The size of this portion in pixels (`f32`).
    pub size: f32,
    /// The vector of [`Property`] structs.
    pub properties: Vec<Property>,
    /// The optional page bounds indicator in pixels (`f32`).
    pub pages: Vec<f32>,
}

impl Default for PortionProperties {
    /// Create a new [`PortionProperties`] that is empty and of zero capacity.
    fn default() -> Self {
        Self {
            size: 0.0,
            properties: Vec::with_capacity(0),
            pages: Vec::with_capacity(0),
        }
    }
}

impl PortionProperties {
    /// A convenience function to get the number of the properties in this portion.
    pub fn len(&self) -> usize {
        self.properties.len()
    }

    /// A convenience function to determine if this portion is empty.
    pub fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }
}

//
// ----- ScrollerStatus
//

/// The possible status of the scrollers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollerStatus {
    /// No action.
    NoAction,
    /// The [`CellGrid`] is being hovered.
    Hovered {
        /// Indicates if the horizontal scrollbar is being hovered.
        is_x_hovered: bool,
        /// Indicates if the vertical scrollbar is being hovered.
        is_y_hovered: bool,
    },
    /// The [`CellGrid`] is being dragged.
    Dragged {
        /// Indicates if the horizontal scrollbar is being dragged.
        is_x_dragged: bool,
        /// Indicates if the vertical scrollbar is being dragged.
        is_y_dragged: bool,
    },
}

//
// ----- Scrollbar
//

/// Definition of a scrollbar to be used within a [`CellGrid`].
#[derive(Debug, Clone, Copy)]
pub struct Scrollbar {
    width: f32,
    margin: Margin,
    scroller_width: f32,
    spacing: Option<f32>,
    minimum: f32,
}

impl Default for Scrollbar {
    /// The default scrollbar that has:
    ///
    /// * the rail width of 10.0,
    ///
    /// * the margin is zero,
    ///
    /// * the scroller width of 10.0,
    ///
    /// * the spacing of 0.0 (on the side scrollbars)
    ///
    /// * the scroller has a minimum length of 4.0.
    fn default() -> Self {
        Self {
            width: 10.0,
            margin: Margin::ZERO,
            scroller_width: 10.0,
            spacing: Some(0.0),
            minimum: 4.0,
        }
    }
}

impl Scrollbar {
    /// Get the rail width of the [`Scrollbar`].
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Get the margin of the [`Scrollbar`].
    pub fn margin(&self) -> Margin {
        self.margin
    }

    /// Get the scroller width of the [`Scrollbar`].
    pub fn scroller_width(&self) -> f32 {
        self.scroller_width
    }

    /// Get the spacing of the [`Scrollbar`].
    pub fn spacing(&self) -> &Option<f32> {
        &self.spacing
    }

    /// Get the minimum scroller size of the [`Scrollbar`].
    pub fn minimum(&self) -> f32 {
        self.minimum
    }

    /// Sets the rail width of the [`Scrollbar`] with a minimum value of 0.0.
    pub fn set_width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into().0.max(0.0);
        self
    }

    /// Sets the margin of the [`Scrollbar`] .
    pub fn set_margin(mut self, margin: Margin) -> Self {
        self.margin = margin;
        self
    }

    /// Sets the scroller width of the [`Scrollbar`] with a minimum value of 1.0.
    ///
    /// Note: The scroller width may be wider than the width and the margin of the
    /// scrollbar. The scroller position will simply be adjusted to prevent the
    /// scroller to appear beyond the [`CellGrid`] edges.
    pub fn set_scroller_width(mut self, scroller_width: impl Into<Pixels>) -> Self {
        self.scroller_width = scroller_width.into().0.max(1.0);
        self
    }

    /// Whether the scrollbar is overlaying the content (`None`), or not overlaying
    /// the content (`Some()`). The value of `Some()` is the additional spacing
    /// between the content and the margin, and has minimum value of 0.0.
    pub fn set_spacing(mut self, spacing: Option<impl Into<Pixels>>) -> Self {
        self.spacing = spacing.map_or(None, |pixels| Some(pixels.into().0.max(0.0)));
        self
    }

    /// Sets the minimum scroller size will be (minimum value of 4.0) when there is
    /// large content present.
    pub fn set_minimum(mut self, minimum: impl Into<Pixels>) -> Self {
        self.minimum = minimum.into().0.max(4.0);
        self
    }
}

//
// ----- Margin
//

/// The margin spacing around the rail.
#[derive(Debug, Clone, Copy)]
pub struct Margin {
    sides: f32,
    ends: f32,
}

impl Margin {
    /// Create a [`Margin`] with zero spacing.
    pub const ZERO: Margin = Margin {
        sides: 0.0,
        ends: 0.0,
    };

    /// Create a [`Margin`] with the provided pixels with a minimum of zero.
    pub fn new(sides: impl Into<Pixels>, ends: impl Into<Pixels>) -> Self {
        Self {
            sides: sides.into().0.max(0.0),
            ends: ends.into().0.max(0.0),
        }
    }

    /// Get the sides of the [`Margin`].
    pub fn sides(&self) -> f32 {
        self.sides
    }

    /// Get the ends of the [`Margin`].
    pub fn ends(&self) -> f32 {
        self.ends
    }
}

//
// ----- CellGridMessage
//

/// Convenient message enum that can be used for cell grid widgets.
#[derive(Debug, Clone, PartialEq)]
pub enum CellGridMessage {
    /// The column or row is resizing.
    Resizing(Option<Id>, Portion, usize, f32),
    /// The column or row has resigned.
    Resized(Option<Id>, Portion, usize, f32),
    /// The content is being scrolled.
    Scrolled(Option<Id>, AbsoluteOffset),
}
