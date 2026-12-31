//! Drawing with CoreGraphics and CoreText. The same functions as `src/gfx.rs`, which does this with GDI+ on Windows:
//! everything counts in pixels from the top left, and the layout is mirrored for right-to-left languages.
use crate::lang::rtl;
use crate::logo::Small;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_app_kit::*;
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use objc2_foundation::*;
use objc2_image_io::{CGImageDestination, CGImageSource};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{HDC, HFONT};

pub fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

pub fn hit(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// 0xRRGGBB to COLORREF (0xBBGGRR).
pub fn cr(rgb: u32) -> COLORREF {
    COLORREF((rgb & 0xff) << 16 | rgb & 0xff00 | rgb >> 16 & 0xff)
}

fn cg(r: &RECT) -> CGRect {
    CGRect::new(CGPoint::new(r.left as f64, r.top as f64), CGSize::new((r.right - r.left) as f64, (r.bottom - r.top) as f64))
}

fn srgb() -> CFRetained<CGColorSpace> {
    // SAFETY: a constant of the framework.
    CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })).expect("sRGB")
}

/// The context behind a handle. Null while only measuring.
fn context<'a>(dc: HDC) -> Option<&'a CGContext> {
    // SAFETY: a handle is always the context of a live `Surface`, or of the view being drawn right now.
    unsafe { (dc.0 as *const CGContext).as_ref() }
}

/// A memory canvas of 32 bits per pixel whose origin is at the top left.
fn canvas(w: i32, h: i32, info: u32) -> CFRetained<CGContext> {
    let (w, h) = (w.max(1) as usize, h.max(1) as usize);
    // SAFETY: CoreGraphics allocates the memory itself.
    let c = unsafe { CGBitmapContextCreate(null_mut(), w, h, 8, w * 4, Some(&srgb()), info) }.expect("bitmap");
    CGContext::translate_ctm(Some(&c), 0.0, h as f64);
    CGContext::scale_ctm(Some(&c), 1.0, -1.0);
    c
}

const OPAQUE: u32 = CGImageAlphaInfo::NoneSkipFirst.0 | CGImageByteOrderInfo::Order32Little.0;
const CLEAR: u32 = CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0;

/// Images are drawn upright although the canvas counts downward.
fn put(c: Option<&CGContext>, img: &CGImage, r: CGRect) {
    CGContext::save_g_state(c);
    CGContext::translate_ctm(c, r.origin.x, r.origin.y + r.size.height);
    CGContext::scale_ctm(c, 1.0, -1.0);
    CGContext::draw_image(c, CGRect::new(CGPoint::new(0.0, 0.0), r.size), Some(img));
    CGContext::restore_g_state(c);
}

/// `1`: the image is nearly black, so it disappears on a dark background.
pub struct Image(CFRetained<CGImage>, bool);

/// The largest picture in a file; icon files hold several.
fn decode(raw: &[u8]) -> Option<CFRetained<CGImage>> {
    let data = CFData::from_bytes(raw);
    // SAFETY: no options, and only indexes below `count`.
    unsafe {
        let s = CGImageSource::with_data(&data, None)?;
        (0..s.count().min(24)).filter_map(|i| s.image_at_index(i, None)).max_by_key(|i| CGImage::width(Some(i)))
    }
}

impl Image {
    pub fn from_bytes(raw: &[u8]) -> Option<Self> {
        let i = decode(raw)?;
        let dark = black(&i);
        Some(Self(i, dark))
    }
    pub fn is_black(&self) -> bool {
        self.1
    }
    pub fn from_file(path: &std::path::Path) -> Option<Self> {
        Some(Self(decode(&std::fs::read(path).ok()?)?, false))
    }
    pub fn size(&self) -> (i32, i32) {
        (CGImage::width(Some(&self.0)).max(1) as i32, CGImage::height(Some(&self.0)).max(1) as i32)
    }
}

/// Only for small icons: the visible part is almost entirely dark.
fn black(i: &CGImage) -> bool {
    let (w, h) = (CGImage::width(Some(i)), CGImage::height(Some(i)));
    if w == 0 || h == 0 || w > 256 || h > 256 {
        return false;
    }
    let c = canvas(20, 20, CLEAR);
    put(Some(&c), i, CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(20.0, 20.0)));
    // SAFETY: 20 rows of 20 pixels, as made above.
    let px = unsafe { std::slice::from_raw_parts(CGBitmapContextGetData(Some(&c)) as *const u32, 400) };
    let (mut seen, mut dark) = (0, 0);
    for c in px.iter().filter(|c| **c >> 24 > 128) {
        seen += 1;
        dark += ((c >> 16 & 255).max(c >> 8 & 255).max(c & 255) < 72) as i32;
    }
    seen > 0 && dark * 10 > seen * 9
}

/// An image in any format macOS knows, as at most `side` pixels each way. Only for the locked process of `logo.rs`.
pub fn shrink(raw: &[u8], side: u32) -> Option<Small> {
    let i = decode(raw)?;
    let (w, h) = (CGImage::width(Some(&i)) as u32, CGImage::height(Some(&i)) as u32);
    let big = w.max(h);
    if w == 0 || h == 0 || big > 4096 {
        return None;
    }
    let (w, h) = if big > side { ((w * side / big).max(1), (h * side / big).max(1)) } else { (w, h) };
    let c = canvas(w as i32, h as i32, CLEAR);
    CGContext::set_interpolation_quality(Some(&c), CGInterpolationQuality::High);
    put(Some(&c), &i, CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w as f64, h as f64)));
    // SAFETY: the canvas has exactly `w * h` pixels without padding.
    let px = unsafe { std::slice::from_raw_parts(CGBitmapContextGetData(Some(&c)) as *const u8, (w * h * 4) as usize) }.to_vec();
    Some(Small { w, h, px })
}

/// The file for a small picture.
pub fn png(s: &Small) -> Option<Vec<u8>> {
    let c = canvas(s.w as i32, s.h as i32, CLEAR);
    if s.px.len() != (s.w * s.h * 4) as usize {
        return None;
    }
    let out = CFMutableData::new(None, 0)?;
    // SAFETY: as above; one image is announced and one is added.
    unsafe {
        std::ptr::copy_nonoverlapping(s.px.as_ptr(), CGBitmapContextGetData(Some(&c)) as *mut u8, s.px.len());
        let d = CGImageDestination::with_data(&out, &CFString::from_static_str("public.png"), 1, None)?;
        d.add_image(&*CGBitmapContextCreateImage(Some(&c))?, None);
        d.finalize().then(|| out.to_vec())
    }
}

/// A bitmap in memory, used for double buffering and the wallpaper cache.
pub struct Surface {
    pub dc: HDC,
    c: CFRetained<CGContext>,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new(_reference: HDC, w: i32, h: i32) -> Self {
        let c = canvas(w, h, OPAQUE);
        Self { dc: HDC(&*c as *const CGContext as *mut c_void), c, w, h }
    }
    pub fn from_pixels(reference: HDC, px: &[u32], w: i32, h: i32) -> Self {
        let s = Self::new(reference, w, h);
        if w > 0 && h > 0 && px.len() == (w * h) as usize {
            // SAFETY: the canvas has exactly `w * h` pixels without padding.
            unsafe { std::ptr::copy_nonoverlapping(px.as_ptr(), s.data(), px.len()) };
        }
        s
    }
    fn data(&self) -> *mut u32 {
        CGBitmapContextGetData(Some(&self.c)) as *mut u32
    }
    fn picture(&self) -> Option<CFRetained<CGImage>> {
        CGBitmapContextCreateImage(Some(&self.c))
    }
    /// Show it stretched to another size (used briefly while the window is being resized).
    pub fn stretch_to(&self, dc: HDC, x: i32, y: i32, w: i32, h: i32) {
        if let Some(i) = self.picture() {
            put(context(dc), &i, cg(&rect(x, y, w, h)));
        }
    }
    /// Place it on the canvas `to` at layout position `x`, which counts from the right when the layout is mirrored.
    pub fn place(&self, to: &Surface, x: i32, y: i32) {
        self.copy_to(to.dc, side_x(x, self.w, to.w), y);
    }
    pub fn copy_to(&self, dc: HDC, x: i32, y: i32) {
        let c = context(dc);
        let to = CGBitmapContextGetData(c) as *mut u32;
        if to.is_null() {
            // The window itself.
            if let Some(i) = self.picture() {
                CGContext::set_interpolation_quality(c, CGInterpolationQuality::None);
                put(c, &i, cg(&rect(x, y, self.w, self.h)));
            }
            return;
        }
        // Between two bitmaps the rows are copied as they are.
        let (tw, th) = (CGBitmapContextGetWidth(c) as i32, CGBitmapContextGetHeight(c) as i32);
        let (left, right) = (x.max(0), (x + self.w).min(tw));
        if left >= right {
            return;
        }
        for row in y.max(0)..(y + self.h).min(th) {
            // SAFETY: `row` and the range of columns lie inside both bitmaps.
            unsafe {
                let from = self.data().add(((row - y) * self.w + left - x) as usize);
                std::ptr::copy_nonoverlapping(from, to.add((row * tw + left) as usize), (right - left) as usize);
            }
        }
    }
}

/// `0` is a CTFont, which AppKit takes for an NSFont. `1`: draws icons.
pub struct Font(pub HFONT, bool);

impl Font {
    pub fn new(px: i32, weight: i32, icon: bool) -> Self {
        // SAFETY: constants of the framework.
        let w = unsafe {
            match weight {
                ..=300 => NSFontWeightLight,
                301..=399 => (NSFontWeightLight + NSFontWeightRegular) / 2.0,
                400..=500 => NSFontWeightRegular,
                _ => NSFontWeightSemibold,
            }
        };
        Self(HFONT(Retained::into_raw(NSFont::systemFontOfSize_weight(px.max(1) as f64, w)) as *mut c_void), icon)
    }
    fn font(&self) -> &NSFont {
        // SAFETY: made in `new` and released in `drop`.
        unsafe { &*(self.0 .0 as *const NSFont) }
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: gives back the reference taken in `new`.
        drop(unsafe { Retained::from_raw(self.0 .0 as *mut NSFont) });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Align(u8);
pub const LEFT: Align = Align(0);
pub const CENTER: Align = Align(1);
pub const RIGHT: Align = Align(2);

/// The layout is computed from the left. For right-to-left languages everything is mirrored here: the real left
/// edge of something `w` wide placed at `x`, on a surface `whole` wide.
pub fn side_x(x: i32, w: i32, whole: i32) -> i32 {
    if rtl() { whole - x - w } else { x }
}

/// Forward and back arrows swap directions when the layout is mirrored.
fn turned(s: &str) -> &str {
    match s {
        "\u{E72B}" => "\u{E72A}",
        "\u{E72A}" => "\u{E72B}",
        "\u{E76B}" => "\u{E76C}",
        "\u{E76C}" => "\u{E76B}",
        _ => s,
    }
}

/// Arabic, Hebrew, and related letters.
fn right_letter(c: char) -> bool {
    c.is_alphabetic() && matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
}

/// This text is written from right to left: decided by its first letter, as on web pages.
pub fn starts_right(s: &str) -> bool {
    s.chars().find(|c| c.is_alphabetic()).is_some_and(right_letter)
}

/// Whether a text is laid out from right to left, including its digits and punctuation. Page titles and bookmarks can
/// be Arabic even when Gennium uses another language.
fn reading(s: &str) -> bool {
    starts_right(s) || rtl() && s.chars().any(right_letter)
}

/// The text with its font; the color comes from the canvas.
fn styled(s: &str, font: &Font, right: bool) -> Retained<NSAttributedString> {
    let look = NSMutableParagraphStyle::new();
    look.setBaseWritingDirection(if right { NSWritingDirection::RightToLeft } else { NSWritingDirection::LeftToRight });
    let yes = NSNumber::new_bool(true);
    let from_context: &NSString = unsafe { &*(kCTForegroundColorFromContextAttributeName as *const CFString as *const NSString) };
    // SAFETY: constants of the framework, and values of the types they ask for.
    unsafe {
        let keys: [&NSString; 3] = [NSFontAttributeName, NSParagraphStyleAttributeName, from_context];
        let values: [&AnyObject; 3] = [font.font(), &look, &yes];
        let all = NSDictionary::from_slices(&keys, &values);
        NSAttributedString::initWithString_attributes(NSAttributedString::alloc(), &NSString::from_str(s), Some(&all))
    }
}

/// NSAttributedString and CFAttributedString are the same object.
fn bridge(s: &NSAttributedString) -> &CFAttributedString {
    unsafe { &*(s as *const NSAttributedString as *const CFAttributedString) }
}

struct Line(CFRetained<CTLine>, f64, f64, f64);

fn measure(l: CFRetained<CTLine>) -> Line {
    let (mut up, mut down) = (0.0, 0.0);
    // SAFETY: both places are valid; the third is not wanted.
    let w = unsafe { l.typographic_bounds(&mut up, &mut down, null_mut()) };
    Line(l, w, up, down)
}

fn line(s: &str, font: &Font, right: bool) -> Line {
    measure(unsafe { CTLine::with_attributed_string(bridge(&styled(s, font, right))) })
}

/// The lines of a paragraph that is `w` wide, and the distance between them.
fn lines(s: &str, w: i32, font: &Font) -> (Vec<Line>, i32) {
    let text = styled(s, font, reading(s));
    let len = text.length() as isize;
    let mut out = Vec::new();
    // SAFETY: every range starts inside the text and is as long as CoreText says.
    unsafe {
        let set = CTTypesetter::with_attributed_string(bridge(&text));
        let mut at = 0;
        while at < len {
            let n = set.suggest_line_break(at, w.max(1) as f64).max(1);
            out.push(measure(set.line(CFRange { location: at, length: n })));
            at += n;
        }
    }
    (out, (font.font().pointSize() * 1.33).round() as i32)
}

pub struct Canvas {
    dc: HDC,
    /// Width of the surface when drawing is mirrored (right-to-left languages), otherwise zero.
    flip: i32,
}

impl Canvas {
    fn c(&self) -> Option<&CGContext> {
        context(self.dc)
    }

    /// The real position of `r`.
    fn at(&self, r: &RECT) -> RECT {
        if self.flip == 0 { *r } else { RECT { left: self.flip - r.right, right: self.flip - r.left, ..*r } }
    }

    pub fn new(to: &Surface) -> Self {
        CGContext::set_interpolation_quality(Some(&to.c), CGInterpolationQuality::High);
        Self { dc: to.dc, flip: if rtl() { to.w } else { 0 } }
    }

    /// Only for measuring text.
    pub fn measure(dc: HDC) -> Self {
        Self { dc, flip: 0 }
    }

    /// High quality canvas for images that are cached once (wallpaper, thumbnails).
    pub fn hq(dc: HDC) -> Self {
        let c = Self::measure(dc);
        CGContext::set_interpolation_quality(c.c(), CGInterpolationQuality::High);
        c
    }

    fn ink(&self, argb: u32) {
        let f = |s: u32| (argb >> s & 255) as f64 / 255.0;
        CGContext::set_rgb_fill_color(self.c(), f(16), f(8), f(0), f(24));
    }

    pub fn fill(&self, r: &RECT, rgb: u32) {
        self.shade(r, 0xff00_0000 | rgb);
    }

    /// A translucent layer of color over an area.
    pub fn shade(&self, r: &RECT, argb: u32) {
        let r = self.at(r);
        if r.right > r.left && r.bottom > r.top {
            self.ink(argb);
            CGContext::fill_rect(self.c(), cg(&r));
        }
    }

    /// Rounded rectangle; color 0xAARRGGBB.
    pub fn round(&self, r: &RECT, radius: i32, argb: u32) {
        self.round2(r, radius, argb, argb);
    }

    /// Rounded rectangle with a color gradient from left to right.
    pub fn round2(&self, r: &RECT, radius: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb2, |c| c.add_round(r, radius));
    }

    /// Outlines in pixels, in one color.
    pub fn outline(&self, all: &[Vec<(f32, f32)>], argb: u32) {
        self.ink(argb);
        let c = self.c();
        for one in all {
            CGContext::begin_path(c);
            for (i, p) in one.iter().enumerate() {
                let x = if self.flip == 0 { p.0 as f64 } else { self.flip as f64 - p.0 as f64 };
                if i == 0 { CGContext::move_to_point(c, x, p.1 as f64) } else { CGContext::add_line_to_point(c, x, p.1 as f64) }
            }
            CGContext::fill_path(c);
        }
    }

    /// A star or a moon.
    fn dot(&self, x: f64, y: f64, r: f64, argb: u32) {
        self.ink(argb);
        CGContext::fill_ellipse_in_rect(self.c(), CGRect::new(CGPoint::new(x - r, y - r), CGSize::new(r * 2.0, r * 2.0)));
    }

    fn pen(&self, argb: u32, t: f64, round: bool) {
        let f = |s: u32| (argb >> s & 255) as f64 / 255.0;
        CGContext::set_rgb_stroke_color(self.c(), f(16), f(8), f(0), f(24));
        CGContext::set_line_width(self.c(), t);
        CGContext::set_line_cap(self.c(), if round { CGLineCap::Round } else { CGLineCap::Butt });
    }

    /// Rounded outline `t` thick, drawn inside `r`.
    pub fn ring(&self, r: &RECT, radius: i32, t: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        let inner = RECT { left: r.left + t, top: r.top + t, right: r.right - t, bottom: r.bottom - t };
        self.shape(r, argb, argb2, |c| {
            c.add_round(r, radius);
            c.add_round(&inner, radius - t);
        });
    }

    /// Cover the four corners of `r` with the background color, so that the image inside looks rounded.
    pub fn corners(&self, r: &RECT, radius: i32, argb: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb, |c| {
            CGContext::add_rect(c.c(), cg(&RECT { left: r.left - 1, top: r.top - 1, right: r.right + 1, bottom: r.bottom + 1 }));
            c.add_round(r, radius);
        });
    }

    fn add_round(&self, r: &RECT, radius: i32) {
        let (l, t, w, h) = (r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        let d = (radius as f64).min(w / 2.0).min(h / 2.0);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if d <= 0.0 {
            return CGContext::add_rect(self.c(), cg(r));
        }
        let (x, y) = (l + w, t + h);
        CGContext::move_to_point(self.c(), l + d, t);
        for (ax, ay, bx, by) in [(x, t, x, t + d), (x, y, x - d, y), (l, y, l, y - d), (l, t, l + d, t)] {
            CGContext::add_arc_to_point(self.c(), ax, ay, bx, by, d);
        }
        CGContext::close_path(self.c());
    }

    /// Fill what `build` adds to the path; parts that overlap cancel out. `r` is already the real position; only the
    /// gradient direction is still mirrored here.
    fn shape(&self, r: &RECT, argb: u32, argb2: u32, build: impl Fn(&Self)) {
        if r.right <= r.left || r.bottom <= r.top {
            return;
        }
        if argb == argb2 {
            CGContext::begin_path(self.c());
            build(self);
            self.ink(argb);
            return CGContext::eo_fill_path(self.c());
        }
        let (a, b) = if self.flip == 0 { (argb, argb2) } else { (argb2, argb) };
        self.clipped(build, |c| c.blend(&[(a, 0.0), (b, 1.0)], (r.left as f64, 0.0), (r.right as f64, 0.0)));
    }

    fn clipped(&self, build: impl Fn(&Self), draw: impl Fn(&Self)) {
        CGContext::save_g_state(self.c());
        CGContext::begin_path(self.c());
        build(self);
        CGContext::eo_clip(self.c());
        draw(self);
        CGContext::restore_g_state(self.c());
    }

    fn blend(&self, stops: &[(u32, f32)], from: (f64, f64), to: (f64, f64)) {
        let parts: Vec<f64> = stops.iter().flat_map(|(c, _)| [16, 8, 0, 24].map(|s| (c >> s & 255) as f64 / 255.0)).collect();
        let places: Vec<f64> = stops.iter().map(|s| s.1 as f64).collect();
        // SAFETY: four parts and one place per color.
        let g = unsafe { CGGradient::with_color_components(Some(&srgb()), parts.as_ptr(), places.as_ptr(), stops.len()) };
        let both = CGGradientDrawingOptions::DrawsBeforeStartLocation | CGGradientDrawingOptions::DrawsAfterEndLocation;
        CGContext::draw_linear_gradient(self.c(), g.as_deref(), CGPoint::new(from.0, from.1), CGPoint::new(to.0, to.1), both);
    }

    /// An arc `t` thick inside `r`; angles in degrees, 0 = right.
    pub fn arc(&self, r: &RECT, t: i32, argb: u32, start: f32, sweep: f32) {
        let r = cg(&self.at(r));
        let t = t.max(1) as f64;
        let (x, y) = (r.origin.x + r.size.width / 2.0, r.origin.y + r.size.height / 2.0);
        let radius = ((r.size.width.min(r.size.height) - t) / 2.0).max(0.0);
        self.pen(argb, t, sweep < 360.0);
        CGContext::begin_path(self.c());
        CGContext::add_arc(self.c(), x, y, radius, (start as f64).to_radians(), (start as f64 + sweep as f64).to_radians(), 0);
        CGContext::stroke_path(self.c());
    }

    /// The Gennium logo: a letter G that runs like an orbit, with a moon where it opens. It is light on dark ground
    /// and dark on light ground.
    pub fn logo(&self, x: i32, y: i32, size: i32) {
        let r = self.at(&rect(x, y, size, size));
        let dark = self.dark_at(r.left + size / 2, r.top + size / 2);
        let (a, b, moon) = if dark { (0xffcf_d6d6, 0xff5f_938f, 0xffff_ffff) } else { (0xff4b_7273, 0xff04_2631, 0xff4b_7273) };
        self.mark(r.left as f64, r.top as f64, size as f64 / 100.0, (a, b), moon);
    }

    /// `k`: pixels per unit of a grid of 100 x 100.
    fn mark(&self, x: f64, y: f64, k: f64, (a, b): (u32, u32), moon: u32) {
        const R: f64 = 36.0;
        let (c, at) = (self.c(), |v: f64| 50.0 + v);
        CGContext::save_g_state(c);
        CGContext::begin_path(c);
        // from the upper right over the left to the right, then the bar into the middle
        CGContext::add_arc(c, x + 50.0 * k, y + 50.0 * k, R * k, (-73.0f64).to_radians(), (-360.0f64).to_radians(), 1);
        CGContext::add_line_to_point(c, x + 59.0 * k, y + 50.0 * k);
        CGContext::set_line_width(c, 14.0 * k);
        CGContext::set_line_cap(c, CGLineCap::Round);
        CGContext::set_line_join(c, CGLineJoin::Round);
        CGContext::replace_path_with_stroked_path(c);
        CGContext::clip(c);
        self.blend(&[(a, 0.0), (b, 1.0)], (x + 22.0 * k, y + 10.0 * k), (x + 66.0 * k, y + 94.0 * k));
        CGContext::restore_g_state(c);
        // The moon is on the same orbit.
        let turn = (-38.0f64).to_radians();
        self.dot(x + at(R * turn.cos()) * k, y + at(R * turn.sin()) * k, 8.6 * k, moon);
    }

    /// Whether what is painted here so far is dark. The window itself cannot be asked; nothing draws the logo there.
    fn dark_at(&self, x: i32, y: i32) -> bool {
        let c = self.c();
        let (p, w, h) = (CGBitmapContextGetData(c) as *const u32, CGBitmapContextGetWidth(c) as i32, CGBitmapContextGetHeight(c) as i32);
        if p.is_null() || w < 1 || h < 1 {
            return true;
        }
        // SAFETY: inside the bitmap, whose rows have no padding.
        let v = unsafe { *p.add((y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize) };
        (v >> 16 & 255) * 3 + (v >> 8 & 255) * 6 + (v & 255) < 1300
    }

    /// A comet: the tab that burns out by itself, and the memory in use.
    fn comet(&self, r: &RECT, px: f64, rgb: u32) {
        let (x, y) = ((r.left + r.right) as f64 / 2.0 - px / 2.0, (r.top + r.bottom) as f64 / 2.0 - px / 2.0);
        let c = self.c();
        self.pen(0xff00_0000 | rgb, (px * 0.092).max(1.0), true);
        for (a, b, d, e) in [(0.52, 0.50, 0.96, 0.06), (0.33, 0.40, 0.62, 0.11), (0.62, 0.69, 0.91, 0.40)] {
            CGContext::begin_path(c);
            CGContext::move_to_point(c, x + a * px, y + b * px);
            CGContext::add_line_to_point(c, x + d * px, y + e * px);
            CGContext::stroke_path(c);
        }
        let d = px * 0.40;
        CGContext::stroke_ellipse_in_rect(c, CGRect::new(CGPoint::new(x + px * 0.09, y + px * 0.52), CGSize::new(d, d)));
    }

    pub fn image(&self, img: &Image, r: &RECT) {
        put(self.c(), &img.0, cg(&self.at(r)));
    }

    /// An image cut to rounded corners.
    pub fn image_round(&self, img: &Image, r: &RECT, radius: i32) {
        let real = self.at(r);
        self.clipped(|c| c.add_round(&real, radius), |c| c.image(img, r));
    }

    /// Fit an image inside the rectangle without stretching it, then clip it to rounded corners.
    pub fn image_fit_round(&self, img: &Image, r: &RECT, radius: i32) {
        let (iw, ih) = img.size();
        let rw = (r.right - r.left).max(1);
        let rh = (r.bottom - r.top).max(1);
        let k = (rw as f64 / iw.max(1) as f64).min(rh as f64 / ih.max(1) as f64);
        let (dw, dh) = ((iw as f64 * k).round() as i32, (ih as f64 * k).round() as i32);
        let fitted = rect(r.left + (rw - dw) / 2, r.top + (rh - dh) / 2, dw.max(1), dh.max(1));
        self.image_round(img, &fitted, radius);
    }

    /// The image fills the area without changing its aspect ratio (like "cover").
    pub fn cover(&self, img: &Image, w: i32, h: i32) {
        let (iw, ih) = img.size();
        let k = (w as f64 / iw as f64).max(h as f64 / ih as f64);
        let (dw, dh) = ((iw as f64 * k).ceil() as i32, (ih as f64 * k).ceil() as i32);
        self.image(img, &rect((w - dw) / 2, (h - dh) / 2, dw, dh));
    }

    pub fn text(&self, s: &str, r: &RECT, font: &Font, rgb: u32, align: Align) {
        let s = if self.flip == 0 { s } else { turned(s) };
        if s.is_empty() {
            return;
        }
        let r = self.at(r);
        if let (true, Some(g)) = (font.1, s.chars().next().filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c))) {
            return self.symbol(g, &r, font, rgb);
        }
        let right = reading(s);
        let marked = if right { crate::lang::hold_units(s) } else { String::new() };
        let s: String = if marked.is_empty() { s } else { &marked }.chars().map(|c| if c == '\n' { ' ' } else { c }).take(400).collect();
        let room = (r.right - r.left) as f64;
        let mut l = line(&s, font, right);
        if l.1 > room + 0.5 {
            // SAFETY: the dots are a line of their own.
            let cut = unsafe { l.0.truncated_line(room, CTLineTruncationType::End, Some(&line("…", font, right).0)) };
            l = match cut {
                Some(c) => measure(c),
                None => return, // not even the dots fit
            };
        }
        let align = match align {
            LEFT if self.flip != 0 => RIGHT,
            RIGHT if self.flip != 0 => LEFT,
            a => a,
        };
        let x = match align {
            CENTER => r.left as f64 + (room - l.1) / 2.0,
            RIGHT => r.right as f64 - l.1,
            _ => r.left as f64,
        };
        let y = r.top as f64 + ((r.bottom - r.top) as f64 - l.2 - l.3) / 2.0 + l.2;
        self.ink(0xff00_0000 | rgb);
        self.write(&l, x, y);
    }

    fn write(&self, l: &Line, x: f64, y: f64) {
        let Some(c) = self.c() else { return };
        // Letters stand upright although the canvas counts downward.
        CGContext::set_text_matrix(Some(c), CGAffineTransform { a: 1.0, b: 0.0, c: 0.0, d: -1.0, tx: 0.0, ty: 0.0 });
        CGContext::set_text_position(Some(c), x.round(), y.round());
        // SAFETY: both are alive.
        unsafe { l.0.draw(c) };
    }

    /// Text on several lines.
    pub fn para(&self, s: &str, r: &RECT, font: &Font, rgb: u32) {
        let r = self.at(r);
        let s: String = s.chars().take(1000).collect();
        let (all, step) = lines(&s, r.right - r.left, font);
        // Arabic paragraphs are right-aligned, because that is where their lines begin.
        let right = reading(&s) || self.flip != 0;
        self.ink(0xff00_0000 | rgb);
        for (i, l) in all.iter().enumerate() {
            let top = r.top + step * i as i32;
            if top + step > r.bottom + step / 2 {
                break;
            }
            let x = if right { r.right as f64 - l.1 } else { r.left as f64 };
            self.write(l, x, top as f64 + (step as f64 - l.2 - l.3) / 2.0 + l.2);
        }
    }

    pub fn para_height(&self, s: &str, w: i32, font: &Font) -> i32 {
        let s: String = s.chars().take(1000).collect();
        let (all, step) = lines(&s, w, font);
        all.len() as i32 * step
    }

    pub fn text_width(&self, s: &str, font: &Font) -> i32 {
        let s: String = s.chars().take(200).collect();
        if s.is_empty() { 0 } else { line(&s, font, reading(&s)).1.ceil() as i32 }
    }

    /// One icon in the middle of `r`.
    fn symbol(&self, g: char, r: &RECT, font: &Font, rgb: u32) {
        let px = font.font().pointSize();
        if g == '\u{ECAD}' {
            return self.comet(r, px, rgb);
        }
        let Some(m) = mask(g, px) else { return };
        let (w, h) = (CGImage::width(Some(&m)) as f64, CGImage::height(Some(&m)) as f64);
        let x = ((r.left + r.right) as f64 - w) / 2.0;
        let y = ((r.top + r.bottom) as f64 - h) / 2.0;
        let c = self.c();
        CGContext::save_g_state(c);
        CGContext::translate_ctm(c, x.round(), y.round() + h);
        CGContext::scale_ctm(c, 1.0, -1.0);
        let area = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w, h));
        CGContext::clip_to_mask(c, area, Some(&m));
        self.ink(0xff00_0000 | rgb);
        CGContext::fill_rect(c, area);
        CGContext::restore_g_state(c);
    }
}

/// The icons of Windows by their number in the font "Segoe Fluent Icons", and the symbol of macOS that means the same.
/// A second name is for versions of macOS that do not have the first one yet.
const SYMBOLS: [(char, &str, &str); 77] = [
    ('\u{E700}', "line.3.horizontal", ""), ('\u{E706}', "sun.max", ""), ('\u{E708}', "moon", ""), ('\u{E70F}', "pencil", ""), ('\u{E710}', "plus", ""),
    ('\u{E711}', "xmark", ""), ('\u{E712}', "ellipsis", ""), ('\u{E713}', "gearshape", ""), ('\u{E714}', "film", ""), ('\u{E716}', "person.2", ""),
    ('\u{E718}', "pin", ""), ('\u{E719}', "bag", ""), ('\u{E71B}', "link", ""), ('\u{E721}', "magnifyingglass", ""), ('\u{E727}', "theatermasks", ""),
    ('\u{E72A}', "chevron.right", ""), ('\u{E72B}', "chevron.left", ""), ('\u{E72C}', "arrow.clockwise", ""), ('\u{E72E}', "lock.fill", ""),
    ('\u{E733}', "nosign", ""), ('\u{E734}', "star", ""), ('\u{E735}', "star.fill", ""), ('\u{E736}', "book", ""), ('\u{E737}', "macwindow", ""),
    ('\u{E738}', "minus", ""), ('\u{E73E}', "checkmark", ""), ('\u{E740}', "arrow.up.left.and.arrow.down.right", ""), ('\u{E749}', "printer", ""),
    ('\u{E74D}', "trash", ""), ('\u{E74E}', "square.and.arrow.down", ""), ('\u{E74F}', "speaker.slash", ""), ('\u{E765}', "keyboard", ""),
    ('\u{E767}', "speaker.wave.2", ""), ('\u{E768}', "play", ""), ('\u{E769}', "pause", ""), ('\u{E76B}', "chevron.left", ""), ('\u{E76C}', "chevron.right", ""),
    ('\u{E76E}', "face.smiling", ""), ('\u{E771}', "paintbrush", ""), ('\u{E774}', "globe", ""), ('\u{E77A}', "pin.slash", ""), ('\u{E77B}', "person", ""),
    ('\u{E77F}', "doc.on.clipboard", ""), ('\u{E790}', "paintpalette", ""), ('\u{E7A6}', "arrow.uturn.forward", ""), ('\u{E7A7}', "arrow.uturn.backward", ""),
    ('\u{E7BA}', "exclamationmark.triangle", ""), ('\u{E7C4}', "rectangle.stack", ""), ('\u{E7E8}', "power", ""), ('\u{E7F8}', "laptopcomputer", ""),
    ('\u{E80F}', "house", ""), ('\u{E81C}', "clock.arrow.circlepath", ""), ('\u{E823}', "clock", ""), ('\u{E896}', "arrow.down.to.line", ""),
    ('\u{E8A3}', "plus.magnifyingglass", ""), ('\u{E8A4}', "books.vertical", ""), ('\u{E8A7}', "rectangle.on.rectangle", ""), ('\u{E8AC}', "character.cursor.ibeam", ""),
    ('\u{E8B3}', "selection.pin.in.out", ""), ('\u{E8B7}', "folder", ""), ('\u{E8B9}', "photo", ""), ('\u{E8BB}', "xmark", ""), ('\u{E8C6}', "scissors", ""),
    ('\u{E8C8}', "doc.on.doc", ""), ('\u{E8D6}', "music.note", ""), ('\u{E8DE}', "folder", ""), ('\u{E8E5}', "doc", ""), ('\u{E8F4}', "folder.badge.plus", ""),
    ('\u{E8FD}', "list.bullet", ""), ('\u{E90C}', "sidebar.left", ""), ('\u{E90D}', "sidebar.right", ""), ('\u{E916}', "timer", ""),
    ('\u{E91B}', "photo.on.rectangle", ""), ('\u{E943}', "chevron.left.forwardslash.chevron.right", ""), ('\u{E946}', "info.circle", ""),
    ('\u{E950}', "memorychip", ""), ('\u{EA18}', "shield", ""),
];
const MORE: [(char, &str, &str); 15] = [
    ('\u{EA3B}', "circle.fill", ""), ('\u{EA86}', "puzzlepiece.extension", ""), ('\u{EA8F}', "bell", ""),
    ('\u{E722}', "camera", ""), ('\u{E7C1}', "camera", ""), ('\u{E720}', "mic", ""), ('\u{E707}', "location", ""),
    ('\u{E8D7}', "key", ""), ('\u{E945}', "arrow.down.to.line", ""), ('\u{E70D}', "chevron.up", ""),
    ('\u{E80A}', "square.grid.2x2", ""), ('\u{E8A5}', "list.bullet", ""), ('\u{E8F1}', "books.vertical", ""),
    ('\u{EC4A}', "gauge.with.dots.needle.67percent", "speedometer"), ('\u{ECAD}', "flame", ""),
];
const LAST: [(char, &str, &str); 2] = [('\u{EFFF}', "leaf", ""), ('\u{F2B7}', "translate", "character.bubble")];

/// Symbol of macOS for an icon number of Windows.
fn named(g: char) -> Option<Retained<NSImage>> {
    let (_, a, b) = SYMBOLS.iter().chain(&MORE).chain(&LAST).find(|s| s.0 == g)?;
    [a, b].into_iter().filter(|n| !n.is_empty()).find_map(|n| NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(n), None))
}

type Masks = HashMap<(char, i32), Option<CFRetained<CGImage>>>;

/// The shape of an icon as a gray picture, white where the color goes. Kept, because every frame draws the same ones.
fn mask(g: char, px: f64) -> Option<CFRetained<CGImage>> {
    thread_local! {
        static SEEN: RefCell<Masks> = RefCell::default();
    }
    let key = (g, (px * 4.0) as i32);
    if let Some(m) = SEEN.with_borrow(|s| s.get(&key).cloned()) {
        return m;
    }
    let made = named(g).and_then(|i| {
        // SAFETY: a constant of the framework.
        let size = NSImageSymbolConfiguration::configurationWithPointSize_weight(px, unsafe { NSFontWeightRegular });
        let i = i.imageWithSymbolConfiguration(&size)?;
        let s = i.size();
        let (w, h) = (s.width.ceil().max(1.0) as usize, s.height.ceil().max(1.0) as usize);
        let gray = CGColorSpace::new_device_gray()?;
        // SAFETY: CoreGraphics allocates the memory itself; both bitmaps are `w` by `h`.
        unsafe {
            let c = CGBitmapContextCreate(null_mut(), w, h, 8, w * 4, Some(&srgb()), CLEAR)?;
            NSGraphicsContext::saveGraphicsState_class();
            NSGraphicsContext::setCurrentContext(Some(&NSGraphicsContext::graphicsContextWithCGContext_flipped(&c, false)));
            i.drawInRect(NSRect::new(NSPoint::new((w as f64 - s.width) / 2.0, (h as f64 - s.height) / 2.0), s));
            NSGraphicsContext::restoreGraphicsState_class();
            // The symbol has a color of its own choosing; only its coverage counts.
            let to = CGBitmapContextCreate(null_mut(), w, h, 8, w, Some(&gray), CGImageAlphaInfo::None.0)?;
            let from = std::slice::from_raw_parts(CGBitmapContextGetData(Some(&c)) as *const u32, w * h);
            let out = std::slice::from_raw_parts_mut(CGBitmapContextGetData(Some(&to)) as *mut u8, w * h);
            out.iter_mut().zip(from).for_each(|(o, f)| *o = (f >> 24) as u8);
            CGBitmapContextCreateImage(Some(&to))
        }
    });
    SEEN.with_borrow_mut(|s| {
        if s.len() > 600 {
            s.clear(); // after many changes of the interface size
        }
        s.insert(key, made.clone());
    });
    made
}

#[path = "../../src/mark.rs"]
#[allow(dead_code)] // what macOS draws with curves of its own is only for the test
pub mod mark;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arah_teks() {
        let f = super::starts_right;
        assert!(f("مرحبا!") && f("(12) مرحبا Gennium") && f("שלום"));
        assert!(!f("Gennium مرحبا") && !f("https://ar.wikipedia.org/wiki/مصر") && !f("123 !") && !f(""));
    }

    /// Every icon the shared code draws must have a symbol here, and macOS must know it.
    #[test]
    fn semua_ikon_ada() {
        for src in [include_str!("../../src/app.rs"), include_str!("../../src/ui.rs"), include_str!("../../src/dl.rs"), include_str!("../../src/ext.rs"), include_str!("../../src/intro.rs"), include_str!("../../src/media.rs")] {
            for part in src.split("\\u{").skip(1) {
                let Some(c) = part.split('}').next().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) else { continue };
                // The three window buttons are those of macOS itself.
                if ('\u{E000}'..='\u{F8FF}').contains(&c) && !matches!(c, '\u{E921}' | '\u{E922}' | '\u{E923}') {
                    assert!(named(c).is_some(), "{:x}", c as u32);
                }
            }
        }
    }

    fn at(s: &Surface, x: i32, y: i32) -> u32 {
        assert!(x < s.w && y < s.h);
        unsafe { *s.data().add((y * s.w + x) as usize) & 0xff_ffff }
    }

    /// Positions, gradients, copies, and letters land where they should, the right way up.
    #[test]
    fn melukis() {
        let s = Surface::new(HDC::default(), 100, 60);
        let c = Canvas::new(&s);
        c.fill(&rect(0, 0, 100, 60), 0x102030);
        c.fill(&rect(10, 5, 20, 10), 0xff0000);
        assert_eq!((at(&s, 10, 5), at(&s, 29, 14), at(&s, 30, 14), at(&s, 10, 15)), (0xff0000, 0xff0000, 0x102030, 0x102030));
        c.round2(&rect(0, 20, 100, 10), 0, 0xff00_0000, 0xffff_ffff);
        assert!(at(&s, 5, 25) & 255 < 40 && at(&s, 95, 25) & 255 > 215);
        let t = Surface::new(HDC::default(), 40, 40);
        s.copy_to(t.dc, -10, -5);
        assert_eq!((at(&t, 0, 0), at(&t, 19, 9), at(&t, 20, 9)), (0xff0000, 0xff0000, 0x102030));
        // A letter T: its bar is at the top.
        let c = Canvas::new(&t);
        c.fill(&rect(0, 0, 40, 40), 0);
        c.text("T", &rect(0, 0, 40, 40), &Font::new(30, 400, false), 0xffffff, CENTER);
        let ink = |y: i32| (0..40).filter(|x| at(&t, *x, y) & 255 > 128).count();
        let rows: Vec<usize> = (0..40).map(ink).filter(|n| *n > 0).collect();
        assert!(rows[0] > 10 && *rows.last().unwrap() < 6, "{rows:?}");
        let p = Surface::from_pixels(HDC::default(), &[1, 2, 3, 4, 5, 6], 3, 2);
        assert_eq!((at(&p, 0, 0), at(&p, 2, 0), at(&p, 0, 1)), (1, 3, 4));
    }

    /// An icon leaves ink in its own color, in the middle of its place.
    #[test]
    fn ikon_terlihat() {
        let s = Surface::new(HDC::default(), 40, 40);
        let c = Canvas::new(&s);
        c.fill(&rect(0, 0, 40, 40), 0);
        c.text("\u{E710}", &rect(0, 0, 40, 40), &Font::new(28, 400, true), 0x00ff00, CENTER);
        let ink: Vec<(i32, i32)> = (0..1600).map(|i| (i % 40, i / 40)).filter(|p| at(&s, p.0, p.1) >> 8 & 255 > 128).collect();
        assert!(ink.len() > 40, "{}", ink.len());
        let (x, y) = (ink.iter().map(|p| p.0).sum::<i32>() / ink.len() as i32, ink.iter().map(|p| p.1).sum::<i32>() / ink.len() as i32);
        assert!((x - 20).abs() < 3 && (y - 20).abs() < 3, "{x} {y}");
    }

    #[test]
    fn mengukur() {
        let (c, f) = (Canvas::measure(HDC::default()), Font::new(20, 400, false));
        assert!(c.text_width("Gennium", &f) > c.text_width("Mad", &f) && c.text_width("", &f) == 0);
        let (one, more) = (c.para_height("satu", 400, &f), c.para_height("satu dua tiga empat lima enam", 80, &f));
        assert!(more >= one * 3 && c.para_height("a\nb", 400, &f) == one * 2, "{one} {more}");
    }

    /// The icon of the application, on the grid Apple gives for it. Run with GENNIUM_IKON=file.png to save it.
    #[test]
    fn ikon_aplikasi() {
        let n = 1024;
        let g = canvas(n, n, CLEAR);
        let c = Canvas::measure(HDC(&*g as *const CGContext as *mut c_void));
        let plate = rect(100, 100, 824, 824);
        c.clipped(|c| c.add_round(&plate, 186), |c| {
            c.blend(&[(0xff0d_3d49, 0.0), (0xff04_2631, 0.45), (0xff04_1420, 1.0)], (0.0, 100.0), (0.0, 924.0));
            for (x, y, r, a) in [(196., 262., 5., 0xc0), (318., 172., 3.4, 0x90), (846., 300., 4.4, 0xb0), (176., 540., 3., 0x90), (760., 846., 3.6, 0x80), (204., 762., 4.4, 0xa0), (640., 158., 3., 0x90), (858., 640., 3., 0x80), (420., 868., 2.8, 0x80)] {
                c.dot(x, y, r, (a as u32) << 24 | 0xcf_d6d6);
            }
        });
        c.mark(232.0, 232.0, 5.6, (0xffcf_d6d6, 0xff5f_938f), 0xffff_ffff);
        let i = CGBitmapContextCreateImage(Some(&g)).unwrap();
        assert!(CGImage::width(Some(&i)) == 1024);
        if let Some(to) = std::env::var_os("GENNIUM_IKON") {
            let out = CFMutableData::new(None, 0).unwrap();
            unsafe {
                let d = CGImageDestination::with_data(&out, &CFString::from_static_str("public.png"), 1, None).unwrap();
                d.add_image(&i, None);
                assert!(d.finalize());
            }
            std::fs::write(to, out.to_vec()).unwrap();
        }
    }

    fn small_file(s: &Surface) -> Vec<u8> {
        let out = CFMutableData::new(None, 0).unwrap();
        unsafe {
            let d = CGImageDestination::with_data(&out, &CFString::from_static_str("public.png"), 1, None).unwrap();
            d.add_image(&s.picture().unwrap(), None);
            assert!(d.finalize());
        }
        out.to_vec()
    }

    /// The outlines that Windows fills look like what is drawn here.
    #[test]
    fn bentuk_sama() {
        use mark::Point;
        let fill = |c: &Canvas, all: &[Vec<Point>], (x, y, k): (f64, f64, f64), paint: &dyn Fn(&Canvas)| {
            for one in all {
                CGContext::save_g_state(c.c());
                CGContext::begin_path(c.c());
                for (i, p) in one.iter().enumerate() {
                    let (x, y) = (x + p.0 as f64 * k, y + p.1 as f64 * k);
                    if i == 0 { CGContext::move_to_point(c.c(), x, y) } else { CGContext::add_line_to_point(c.c(), x, y) }
                }
                CGContext::close_path(c.c());
                CGContext::eo_clip(c.c());
                paint(c);
                CGContext::restore_g_state(c.c());
            }
        };
        let flat = |argb: u32| move |c: &Canvas| { c.ink(argb); CGContext::fill_rect(c.c(), CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(900.0, 900.0))) };
        let (w, h) = (520, 200);
        let blank = || { let s = Surface::new(HDC::default(), w, h); Canvas::new(&s).fill(&rect(0, 0, w, h), 0x041420); s };
        // Share of the pixels that differ clearly, among those that are painted at all.
        let far = |a: &Surface, b: &Surface| {
            let gap = |p: u32, q: u32| [16, 8, 0].iter().map(|s| (p >> s & 255).abs_diff(q >> s & 255)).sum::<u32>();
            let all = (0..w * h).map(|i| (at(a, i % w, i / w), at(b, i % w, i / w)));
            let (mut seen, mut bad) = (0, 0);
            for (p, q) in all.filter(|(p, q)| gap(*p, 0x041420) > 30 || gap(*q, 0x041420) > 30) {
                seen += 1;
                bad += (gap(p, q) > 120) as i32;
            }
            assert!(seen > 500);
            bad as f64 / seen as f64
        };

        let (a, b) = (blank(), blank());
        Canvas::new(&a).logo(150, 0, 200);
        let c = Canvas::new(&b);
        fill(&c, &mark::letter(), (150.0, 0.0, 2.0), &|c| c.blend(&[(0xffcf_d6d6, 0.0), (0xff5f_938f, 1.0)], (194.0, 20.0), (282.0, 188.0)));
        fill(&c, &[mark::moon()], (150.0, 0.0, 2.0), &flat(0xffff_ffff));
        assert!(far(&a, &b) < 0.01, "logo {}", far(&a, &b));

        let (a, b) = (blank(), blank());
        Canvas::new(&a).comet(&rect(0, 0, 200, 200), 180.0, 0xcfd6d6);
        fill(&Canvas::new(&b), &mark::comet(), (10.0, 10.0, 180.0), &flat(0xffcf_d6d6));
        assert!(far(&a, &b) < 0.01, "comet {}", far(&a, &b));
        // Run with GENNIUM_BENTUK=file to see them side by side: above as on macOS, below as on Windows.
        if let Some(to) = std::env::var_os("GENNIUM_BENTUK") {
            let s = Surface::new(HDC::default(), 700, 400);
            let c = Canvas::new(&s);
            c.fill(&rect(0, 0, 700, 400), 0x041420);
            c.logo(0, 0, 200);
            c.comet(&rect(200, 0, 200, 200), 150.0, 0xcfd6d6);
            fill(&c, &mark::letter(), (0.0, 200.0, 2.0), &|c| c.blend(&[(0xffcf_d6d6, 0.0), (0xff5f_938f, 1.0)], (44.0, 220.0), (132.0, 388.0)));
            fill(&c, &[mark::moon()], (0.0, 200.0, 2.0), &flat(0xffff_ffff));
            fill(&c, &mark::comet(), (225.0, 225.0, 150.0), &flat(0xffcf_d6d6));
            std::fs::write(to, small_file(&s)).unwrap();
        }
    }

    /// The logo turns dark on light ground and light on dark ground, so it can always be seen.
    #[test]
    fn logo_terlihat() {
        for back in [0x041420, 0xcfd6d6] {
            let s = Surface::new(HDC::default(), 64, 64);
            let c = Canvas::new(&s);
            c.fill(&rect(0, 0, 64, 64), back);
            c.logo(0, 0, 64);
            let far = |p: u32| [16, 8, 0].iter().map(|b| (p >> b & 255).abs_diff(back >> b & 255)).sum::<u32>() > 180;
            let n = (0..64 * 64).filter(|i| far(at(&s, i % 64, i / 64))).count();
            assert!(n > 500, "{back:06x} {n}");
        }
    }

    #[test]
    fn gambar_kecil() {
        let small = shrink(include_bytes!("../../assets/gennium.ico"), 64).unwrap();
        let p = png(&small).unwrap();
        assert!((small.w, small.h) == (64, 64) && p.starts_with(b"\x89PNG") && Image::from_bytes(&p).unwrap().size() == (64, 64));
        assert!(shrink(&p, 64).unwrap() == small);
        assert!(shrink(b"<!doctype html><title>404</title>", 64).is_none());
    }
}
