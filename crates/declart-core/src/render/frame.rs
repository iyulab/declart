//! The canvas of a picture whose size follows from its content.

use crate::render::{font, svg::TITLE_INSET, theme::Theme};

/// Space between the content and the canvas edge.
const PADDING: f32 = 24.0;
/// Height kept for the title, and the gap below it.
const TITLE_AREA: f32 = 50.0;
const TITLE_GAP: f32 = 10.0;
/// A picture narrower than this is widened for a title that needs it; a longer title wraps.
const TITLE_ROOM: f32 = 480.0;

/// The box the content takes, in whatever coordinates it was laid out in.
#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    pub(crate) x0: f32,
    pub(crate) y0: f32,
    pub(crate) x1: f32,
    pub(crate) y1: f32,
}

impl Bounds {
    pub(crate) fn empty() -> Self {
        Self {
            x0: f32::INFINITY,
            y0: f32::INFINITY,
            x1: f32::NEG_INFINITY,
            y1: f32::NEG_INFINITY,
        }
    }

    pub(crate) fn add(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.x0 = self.x0.min(x0);
        self.y0 = self.y0.min(y0);
        self.x1 = self.x1.max(x1);
        self.y1 = self.y1.max(y1);
    }

    /// Adds a box of `w` × `h` centred on (`cx`, `cy`).
    pub(crate) fn add_centered(&mut self, (cx, cy): (f32, f32), w: f32, h: f32) {
        self.add(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0);
    }
}

/// A canvas drawn close around its content, with room for the title.
pub(crate) struct Frame {
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// What to add to a content coordinate to place it on the canvas.
    pub(crate) dx: f32,
    pub(crate) dy: f32,
}

impl Frame {
    pub(crate) const TITLE_Y: f32 = TITLE_AREA / 2.0;

    pub(crate) fn around(content: Bounds, title: Option<&str>, theme: &Theme) -> Self {
        let (top, title_w) = match title {
            Some(t) => (
                TITLE_AREA + TITLE_GAP,
                (font::measure_text(t, theme.typography.title_size) + 2.0 * TITLE_INSET)
                    .min(TITLE_ROOM),
            ),
            None => (PADDING, 0.0),
        };
        let content_w = content.x1 - content.x0;
        let width = (content_w + 2.0 * PADDING).max(title_w).ceil();
        let height = (top + content.y1 - content.y0 + PADDING).ceil();
        Self {
            width,
            height,
            dx: (width - content_w) / 2.0 - content.x0,
            dy: top - content.y0,
        }
    }
}
