//! Bitmaps converted once to the pixels the canvas blends, to be drawn many times.

use super::wide;

/// What every pixel of a row has in common, for the row loops' shortcuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fill {
    /// All opaque: copied at full opacity.
    Opaque,
    /// All transparent: skipped.
    Clear,
    /// Neither: blended.
    Mixed,
}

impl Fill {
    /// The fill of pixels that are all opaque and all transparent, as the row loops report.
    pub(super) fn of((opaque, clear): (bool, bool)) -> Self {
        match (opaque, clear) {
            (true, _) => Self::Opaque,
            (_, true) => Self::Clear,
            _ => Self::Mixed,
        }
    }
}

/// A non-premultiplied RGBA8 image converted once to `0xAARRGGBB`, the pixels the canvas blends,
/// so that drawing it with [`Frame::bitmap_scaled`](crate::Frame::bitmap_scaled) converts nothing.
///
/// # Examples
///
/// ```
/// # use cpui_render::{Bitmap, Rect};
/// // Convert once, then draw on every frame without converting again.
/// let tile = Bitmap::from_rgba(2, 2, &[255; 16]).unwrap();
/// # cpui_render::doctest::frame(|frame| {
/// let clip = frame.bounds();
/// frame.bitmap_scaled(Rect::new(10.0, 10.0, 40.0, 40.0), &tile, clip);
/// # });
/// ```
#[derive(Clone, Debug)]
pub struct Bitmap {
    pub(super) width: usize,
    pub(super) height: usize,
    /// Non-premultiplied `0xAARRGGBB`, row by row.
    pub(super) pixels: Box<[u32]>,
    /// The fill of each row.
    pub(super) fills: Box<[Fill]>,
}

impl Bitmap {
    /// Converts `width` × `height` non-premultiplied RGBA8 pixels, or `None` when either is 0 or
    /// `rgba` does not hold exactly that many.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui_render::Bitmap;
    /// let bitmap = Bitmap::from_rgba(2, 1, &[255, 0, 0, 255, 0, 0, 255, 128]).unwrap();
    /// assert_eq!((bitmap.width(), bitmap.height()), (2, 1));
    /// assert!(Bitmap::from_rgba(2, 2, &[0; 8]).is_none());
    /// ```
    pub fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        let (width, height) = (width as usize, height as usize);
        let bytes = width.checked_mul(height)?.checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() != bytes {
            return None;
        }
        let mut pixels = vec![0; width * height].into_boxed_slice();
        let fills = pixels
            .chunks_exact_mut(width)
            .zip(rgba.chunks_exact(width * 4))
            .map(|(row, line)| Fill::of(wide::swizzle_flagged(row, line)))
            .collect();
        Some(Self {
            width,
            height,
            pixels,
            fills,
        })
    }

    /// Its width in pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui_render::Bitmap;
    /// let bitmap = Bitmap::from_rgba(3, 1, &[0; 12]).unwrap();
    /// assert_eq!(bitmap.width(), 3);
    /// ```
    pub fn width(&self) -> u32 {
        self.width as u32
    }

    /// Its height in pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui_render::Bitmap;
    /// let bitmap = Bitmap::from_rgba(1, 3, &[0; 12]).unwrap();
    /// assert_eq!(bitmap.height(), 3);
    /// ```
    pub fn height(&self) -> u32 {
        self.height as u32
    }
}
