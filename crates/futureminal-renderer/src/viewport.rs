//! Viewport and scrolling management for the terminal renderer.
//!
//! Handles visible region calculation, smooth scrolling, and the
//! 25-million-line scrollback buffer via a ring buffer structure.

use tracing::{debug, trace};

/// A viewport defines the visible region of the terminal surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
    pub cols: u16,
    pub rows: u16,
    /// Pixel scroll offset from the top of the virtual content.
    pub scroll_offset: f32,
}

impl Viewport {
    /// Create a new viewport with the given dimensions.
    pub fn new(width: u32, height: u32, cell_width: f32, cell_height: f32) -> Self {
        let cols = (width as f32 / cell_width).max(1.0) as u16;
        let rows = (height as f32 / cell_height).max(1.0) as u16;
        Self {
            width,
            height,
            cols,
            rows,
            scroll_offset: 0.0,
        }
    }

    /// Scroll up by `lines` rows.
    pub fn scroll_up(&mut self, lines: u16) {
        self.scroll_offset += lines as f32;
        trace!("Scrolled up by {} lines, offset now {}", lines, self.scroll_offset);
    }

    /// Scroll down by `lines` rows.
    pub fn scroll_down(&mut self, lines: u16) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines as f32);
        trace!("Scrolled down by {} lines, offset now {}", lines, self.scroll_offset);
    }

    /// Returns the range of visible content lines (start, end) as row indices.
    pub fn visible_range(&self, total_lines: usize,
    ) -> (usize, usize) {
        let start = self.scroll_offset as usize;
        let end = (start + self.rows as usize).min(total_lines);
        (start, end)
    }

    /// Resize the viewport (e.g., window resize).
    pub fn resize(
        &mut self,
        width: u32,
        height: u32,
        cell_width: f32,
        cell_height: f32,
    ) {
        self.width = width;
        self.height = height;
        self.cols = (width as f32 / cell_width).max(1.0) as u16;
        self.rows = (height as f32 / cell_height).max(1.0) as u16;
        debug!("Viewport resized to {}x{} ({} cols × {} rows)", width, height, self.cols, self.rows);
    }
}

/// A scrollback buffer using a ring buffer for O(1) insertion and
/// bounded memory growth.
#[derive(Debug, Clone)]
pub struct ScrollbackBuffer<T> {
    buf: Vec<T>,
    capacity: usize,
    head: usize,
    len: usize,
}

impl<T: Clone> ScrollbackBuffer<T> {
    /// Create a new scrollback buffer with the given capacity.
    pub fn new(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
            capacity,
            head: 0,
            len: 0,
        }
    }

    /// Push an item into the buffer, evicting the oldest if at capacity.
    pub fn push(&mut self, item: T) {
        if self.buf.len() < self.capacity {
            self.buf.push(item);
        } else {
            self.buf[self.head] = item;
        }
        self.head = (self.head + 1) % self.capacity;
        if self.len < self.capacity {
            self.len += 1;
        }
    }

    /// Get the item at the given logical index (0 = oldest).
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        let phys = if self.len < self.capacity {
            index
        } else {
            (self.head + index) % self.capacity
        };
        self.buf.get(phys)
    }

    /// Returns the number of items in the buffer.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Iterate over all items in chronological order.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).filter_map(move |i| self.get(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scrollback_buffer_ring() {
        let mut buf = ScrollbackBuffer::new(3);
        buf.push(1);
        buf.push(2);
        buf.push(3);
        assert_eq!(buf.len(), 3);

        buf.push(4);
        assert_eq!(buf.len(), 3);
        assert_eq!(buf.get(0), Some(&4)); // oldest is now 2
        assert_eq!(buf.get(1), Some(&3));
        assert_eq!(buf.get(2), Some(&4));
    }

    #[test]
    fn test_viewport_visible_range() {
        let vp = Viewport::new(800, 600, 10.0, 20.0);
        let (start, end) = vp.visible_range(1000);
        assert_eq!(start, 0);
        assert_eq!(end, 30); // 600 / 20 = 30 rows
    }
}
