// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! This copy's own icon (`assets/icon.svg`), embedded in the binary. Droiduin's logos are the
//! official Droiduin's and are not used here.
//!
//! Each is rasterized at exactly the device pixels it covers (its logical size times the
//! window's scale factor) and cached per size. GPUI's own SVG images are rasterized from the
//! SVG's intrinsic size and then scaled down on the GPU without mipmaps, which leaves jagged
//! edges at small sizes.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use gpui::{
    App, DevicePixels, ImageSource, Img, Pixels, RenderImage, Size, Styled as _, SvgSize, Window,
    img, size,
};
use gpui_component::ActiveTheme as _;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Logo {
    /// The sidebar header.
    Horizontal,
    /// The About page.
    Vertical,
    /// The sidebar header of a narrow window.
    Mascot,
}

const ICON: &[u8] = include_bytes!("../../../assets/icon.svg");

/// A rasterized logo's key: variant, dark theme, device-pixel width and height.
type Key = (Logo, bool, i32, i32);

thread_local! {
    /// Rasterized logos by key.
    static CACHE: RefCell<HashMap<Key, Arc<RenderImage>>> = RefCell::new(HashMap::new());
}

/// `logo` for the current theme as an image element of `logical` size; the artwork keeps its
/// aspect ratio inside it.
pub fn logo(logo: Logo, logical: Size<Pixels>, window: &Window, cx: &App) -> Img {
    let scale = window.scale_factor();
    let device = |p: Pixels| (f32::from(p) * scale).ceil() as i32;
    let (w, h) = (device(logical.width), device(logical.height));
    let dark = cx.theme().is_dark();
    let image = CACHE.with_borrow_mut(|cache| {
        cache
            .entry((logo, dark, w, h))
            .or_insert_with(|| {
                rasterize(cx, ICON, size(DevicePixels(w), DevicePixels(h)))
            })
            .clone()
    });
    img(ImageSource::Render(image))
        .w(logical.width)
        .h(logical.height)
}

/// Rasterizes an embedded SVG to fit `size` device pixels.
fn rasterize(cx: &App, bytes: &[u8], size: Size<DevicePixels>) -> Arc<RenderImage> {
    let renderer = cx.svg_renderer();
    let svg = renderer
        .parse_svg(bytes)
        .expect("embedded logo is valid SVG");
    renderer
        .render_parsed(&svg, SvgSize::Size(size))
        .expect("embedded logo rasterizes")
}
