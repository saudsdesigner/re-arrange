//! Puts the scene on the graphics card: Direct2D for shapes and text, and
//! DirectComposition to lay the result over the desktop with real transparency.

use crate::{
    draw::{Face, Ink, Op, Pic, Rect, Side},
    scene::Measure,
};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};
use windows::{
    core::{w, Interface, Result, PCWSTR},
    Win32::{
        Foundation::{HANDLE, HMODULE, HWND},
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP},
            Direct3D11::*,
            DirectComposition::{
                DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
            },
            DirectWrite::*,
            Dxgi::{Common::*, *},
        },
    },
};
use windows_numerics::{Matrix3x2, Vector2};

const FAMILY: PCWSTR = w!("IBM Plex Sans Arabic");

/// Fonts, and the shapes of the words drawn lately.
pub struct Words {
    factory: IDWriteFactory5,
    fonts: IDWriteFontCollection1,
    icons: Vec<u16>,
    formats: HashMap<(u32, Face), IDWriteTextFormat>,
    ready: HashMap<u64, (IDWriteTextLayout, f32, u32)>,
    round: u32,
}

impl Words {
    pub fn new(files: &[&'static [u8]]) -> Result<Self> {
        unsafe {
            let factory: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let loader = factory.CreateInMemoryFontFileLoader()?;
            factory.RegisterFontFileLoader(&loader)?;
            let set = factory.CreateFontSetBuilder()?;
            for file in files {
                let file =
                    loader.CreateInMemoryFontFileReference(&factory, file.as_ptr().cast(), file.len() as u32, None)?;
                set.AddFontFile(&file)?;
            }
            let fonts = factory.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)?;
            // The icon font goes by whatever name is written in it.
            let mut icons = vec![0];
            for i in 0..fonts.GetFontFamilyCount() {
                let names = fonts.GetFontFamily(i)?.GetFamilyNames()?;
                let mut name = vec![0u16; names.GetStringLength(0)? as usize + 1];
                names.GetString(0, &mut name)?;
                if String::from_utf16_lossy(&name).to_lowercase().contains("lucide") {
                    icons = name;
                }
            }
            Ok(Words {
                factory,
                fonts,
                icons,
                formats: HashMap::new(),
                ready: HashMap::new(),
                round: 0,
            })
        }
    }

    fn format(&mut self, size: f32, face: Face) -> Result<IDWriteTextFormat> {
        if let Some(format) = self.formats.get(&(size.to_bits(), face)) {
            return Ok(format.clone());
        }
        let ours: IDWriteFontCollection = self.fonts.cast()?;
        let (family, from, weight) = match face {
            Face::Plain => (FAMILY, Some(&ours), DWRITE_FONT_WEIGHT_NORMAL),
            Face::Bold => (FAMILY, Some(&ours), DWRITE_FONT_WEIGHT_SEMI_BOLD),
            Face::Icon => (PCWSTR(self.icons.as_ptr()), Some(&ours), DWRITE_FONT_WEIGHT_NORMAL),
            Face::System => (w!("Segoe UI Variable Text"), None, DWRITE_FONT_WEIGHT_NORMAL),
            Face::Code => (w!("Consolas"), None, DWRITE_FONT_WEIGHT_NORMAL),
        };
        let format = unsafe {
            let (style, stretch) = (DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL);
            let format = self
                .factory
                .CreateTextFormat(family, from, weight, style, stretch, size, w!(""))?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            format
        };
        self.formats.insert((size.to_bits(), face), format.clone());
        Ok(format)
    }

    fn layout(&mut self, text: &str, size: f32, face: Face) -> Result<(IDWriteTextLayout, f32)> {
        let mut key = DefaultHasher::new();
        (text, size.to_bits(), face).hash(&mut key);
        let key = key.finish();
        if let Some((layout, width, seen)) = self.ready.get_mut(&key) {
            *seen = self.round;
            return Ok((layout.clone(), *width));
        }
        let format = self.format(size, face)?;
        let wide: Vec<u16> = text.encode_utf16().collect();
        let (layout, width) = unsafe {
            let layout = self.factory.CreateTextLayout(&wide, &format, 4000.0, size * 2.0)?;
            if text
                .chars()
                .find(|c| c.is_alphabetic())
                .is_some_and(|c| matches!(c, '\u{590}'..='\u{8ff}'))
            {
                layout.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)?;
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            layout.SetMaxWidth(m.widthIncludingTrailingWhitespace.ceil() + 1.0)?;
            (layout, m.widthIncludingTrailingWhitespace)
        };
        self.ready.insert(key, (layout.clone(), width, self.round));
        Ok((layout, width))
    }

    /// Called once per frame: words not drawn for a while are dropped.
    fn turn(&mut self) {
        self.round = self.round.wrapping_add(1);
        if self.ready.len() > 600 {
            let round = self.round;
            self.ready.retain(|_, (.., seen)| round.wrapping_sub(*seen) < 30);
        }
    }
}

impl Measure for Words {
    fn width(&mut self, text: &str, size: f32, face: Face) -> f32 {
        self.layout(text, size, face).map_or(0.0, |l| l.1)
    }
}

fn paint(card: &mut Card, words: &mut Words, ops: &[Op], origin: (f32, f32)) {
    card.round = card.round.wrapping_add(1);
    let on = &card.context.clone();
    let brush = &card.brush.clone();
    let area = |r: &Rect| D2D_RECT_F {
        left: r.x - origin.0,
        top: r.y - origin.1,
        right: r.x + r.w - origin.0,
        bottom: r.y + r.h - origin.1,
    };
    let rounded = |r: &Rect, round: f32| {
        let round = round.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        D2D1_ROUNDED_RECT {
            rect: area(r),
            radiusX: round,
            radiusY: round,
        }
    };
    let dip = |i: &Ink| D2D1_COLOR_F {
        r: i.r,
        g: i.g,
        b: i.b,
        a: i.a,
    };
    unsafe {
        for op in ops {
            match op {
                Op::Fill { at, round, ink } => {
                    if ink.a <= 0.003 || at.w <= 0.0 || at.h <= 0.0 {
                        continue;
                    }
                    brush.SetColor(&dip(ink));
                    on.FillRoundedRectangle(&rounded(at, *round), brush);
                }
                Op::Line { at, round, ink, width } => {
                    if ink.a <= 0.003 || at.w <= 0.0 || at.h <= 0.0 {
                        continue;
                    }
                    brush.SetColor(&dip(ink));
                    on.DrawRoundedRectangle(&rounded(&at.grow(-width / 2.0), *round), brush, *width, None);
                }
                Op::Text {
                    text,
                    at,
                    size,
                    face,
                    ink,
                    side,
                } => {
                    if ink.a <= 0.003 || text.is_empty() {
                        continue;
                    }
                    let Ok((layout, width)) = words.layout(text, *size, *face) else {
                        continue;
                    };
                    let x = match side {
                        Side::Left => at.x,
                        Side::Right => at.right() - width,
                        Side::Center => at.cx() - width / 2.0,
                    };
                    brush.SetColor(&dip(ink));
                    let from = Vector2 {
                        x: x - origin.0,
                        y: at.cy() - size - origin.1,
                    };
                    on.DrawTextLayout(from, &layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
                }
                Op::Arc {
                    x,
                    y,
                    r,
                    from,
                    sweep,
                    width,
                    ink,
                } => {
                    if ink.a <= 0.003 || *sweep <= 0.001 || *r <= 0.0 {
                        continue;
                    }
                    brush.SetColor(&dip(ink));
                    let (x, y) = (x - origin.0, y - origin.1);
                    if *sweep >= std::f32::consts::TAU - 0.002 {
                        on.DrawEllipse(&circle(x, y, *r), brush, *width, None);
                    } else if let Ok(shape) = card.arc(x, y, *r, *from, *sweep) {
                        on.DrawGeometry(&shape, brush, *width, None);
                    }
                }
                Op::Stroke { from, to, width, ink } => {
                    if ink.a <= 0.003 {
                        continue;
                    }
                    brush.SetColor(&dip(ink));
                    let at = |p: &(f32, f32)| Vector2 {
                        x: p.0 - origin.0,
                        y: p.1 - origin.1,
                    };
                    on.DrawLine(at(from), at(to), brush, *width, &card.ends);
                }
                Op::Glaze { x, y, r, inner, outer } => {
                    if *r <= 0.0 {
                        continue;
                    }
                    let (x, y) = (x - origin.0, y - origin.1);
                    if let Ok(glaze) = card.round_wash(*inner, *outer) {
                        glaze.SetCenter(Vector2 { x, y });
                        // The light comes from above.
                        glaze.SetGradientOriginOffset(Vector2 { x: 0.0, y: -0.38 * r });
                        glaze.SetRadiusX(*r);
                        glaze.SetRadiusY(*r);
                        on.FillEllipse(&circle(x, y, *r), &glaze);
                    }
                }
                Op::Petal {
                    x,
                    y,
                    r,
                    tall,
                    from,
                    sweep,
                    foot,
                    tip,
                    rim,
                    alpha,
                } => {
                    if *alpha <= 0.003 || *tall <= 0.3 || *sweep <= 0.002 {
                        continue;
                    }
                    let Ok(leaf) = card.petal(*r) else { continue };
                    let Ok(fill) = card.wash(foot.fade(*alpha), tip.fade(*alpha)) else {
                        continue;
                    };
                    fill.SetStartPoint(Vector2 { x: 0.0, y: 0.0 });
                    fill.SetEndPoint(Vector2 { x: 0.0, y: leaf.size });
                    let mut before = Matrix3x2::identity();
                    on.GetTransform(&mut before);
                    // Stood on the circle, facing outwards, as wide and as tall as asked.
                    let (sin, cos) = (from + sweep / 2.0).sin_cos();
                    let wide = r * sweep / leaf.size * before.m11;
                    let high = tall / leaf.size * before.m22;
                    let (x, y) = (x - origin.0 + r * sin, y - origin.1 - r * cos);
                    on.SetTransform(&Matrix3x2 {
                        m11: cos * wide,
                        m12: sin * wide,
                        m21: sin * high,
                        m22: -cos * high,
                        m31: x * before.m11 + before.m31,
                        m32: y * before.m22 + before.m32,
                    });
                    on.DrawGeometryRealization(&leaf.body, &fill);
                    if rim.a > 0.003 {
                        brush.SetColor(&dip(&rim.fade(*alpha)));
                        on.DrawGeometryRealization(&leaf.edge, brush);
                    }
                    on.SetTransform(&before);
                }
                Op::Engraving { x, y, r, light, ink } => {
                    if ink.a <= 0.003 || *r <= 1.0 {
                        continue;
                    }
                    let Ok(rose) = card.rose() else { continue };
                    let by = r / ROSE;
                    // Everything below is drawn as large as it was cut, then brought to size.
                    let (sin, cos) = light.sin_cos();
                    let shine = card.shine(*ink);
                    if let Ok(shine) = shine {
                        shine.SetStartPoint(Vector2 {
                            x: -ROSE * cos,
                            y: -ROSE * sin,
                        });
                        shine.SetEndPoint(Vector2 {
                            x: ROSE * cos,
                            y: ROSE * sin,
                        });
                        let mut before = Matrix3x2::identity();
                        on.GetTransform(&mut before);
                        on.SetTransform(&Matrix3x2 {
                            m11: by * before.m11,
                            m12: 0.0,
                            m21: 0.0,
                            m22: by * before.m22,
                            m31: (x - origin.0) * before.m11 + before.m31,
                            m32: (y - origin.1) * before.m22 + before.m32,
                        });
                        on.DrawGeometryRealization(&rose, &shine);
                        on.SetTransform(&before);
                    }
                }
                Op::Plate { at, round, top, foot } => {
                    if top.a.max(foot.a) <= 0.003 || at.w <= 0.0 || at.h <= 0.0 {
                        continue;
                    }
                    if let Ok(fill) = card.wash(*top, *foot) {
                        let (x, y) = (at.x - origin.0, at.y - origin.1);
                        fill.SetStartPoint(Vector2 { x, y });
                        fill.SetEndPoint(Vector2 { x, y: y + at.h });
                        on.FillRoundedRectangle(&rounded(at, *round), &fill);
                    }
                }
                Op::Image { pic, at, round, alpha } => {
                    if *alpha <= 0.003 || at.w <= 0.0 || at.h <= 0.0 {
                        continue;
                    }
                    let Ok(picture) = card.picture(pic) else { continue };
                    let by = (at.w / pic.w as f32).max(at.h / pic.h as f32);
                    let shape = D2D1_BITMAP_BRUSH_PROPERTIES1 {
                        extendModeX: D2D1_EXTEND_MODE_CLAMP,
                        extendModeY: D2D1_EXTEND_MODE_CLAMP,
                        // Much smaller than it is, the other way would leave specks.
                        interpolationMode: if by < 0.4 {
                            D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC
                        } else {
                            D2D1_INTERPOLATION_MODE_ANISOTROPIC
                        },
                    };
                    let Ok(fill) = on.CreateBitmapBrush(&picture, Some(&shape), None) else {
                        continue;
                    };
                    // Tall pages show their top, everything else its middle.
                    let spare = pic.h as f32 * by - at.h;
                    let up = if pic.h > pic.w { 0.16 } else { 0.5 };
                    fill.SetTransform(&Matrix3x2 {
                        m11: by,
                        m12: 0.0,
                        m21: 0.0,
                        m22: by,
                        m31: at.cx() - pic.w as f32 * by / 2.0 - origin.0,
                        m32: at.y - spare * up - origin.1,
                    });
                    fill.SetOpacity(alpha.min(1.0));
                    on.FillRoundedRectangle(&rounded(at, *round), &fill);
                }
                Op::Scale { by, x, y } => {
                    let (x, y) = (x - origin.0, y - origin.1);
                    let (dx, dy) = (x - x * by, y - y * by);
                    on.SetTransform(&Matrix3x2 {
                        m11: *by,
                        m12: 0.0,
                        m21: 0.0,
                        m22: *by,
                        m31: dx,
                        m32: dy,
                    });
                }
                Op::Restore => on.SetTransform(&Matrix3x2::identity()),
                Op::Clip(at) => on.PushAxisAlignedClip(&area(at), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE),
                Op::Unclip => on.PopAxisAlignedClip(),
            }
        }
    }
    words.turn();
    card.forget();
}

fn circle(x: f32, y: f32, r: f32) -> D2D1_ELLIPSE {
    D2D1_ELLIPSE {
        point: Vector2 { x, y },
        radiusX: r,
        radiusY: r,
    }
}

fn bitmap(target: bool) -> D2D1_BITMAP_PROPERTIES1 {
    let format = D2D1_PIXEL_FORMAT {
        format: DXGI_FORMAT_B8G8R8A8_UNORM,
        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
    };
    let options = if target {
        D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW
    } else {
        D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW
    };
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: format,
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        ..Default::default()
    }
}

/// Two colours as strong as they can be, and how strong they were: while
/// something fades in or out its colours stay the same.
fn mixture(from: Ink, to: Ink) -> ([u32; 2], [Ink; 2], f32) {
    let strength = from.a.max(to.a).clamp(0.001, 1.0);
    let whole = [from, to].map(|i| Ink {
        a: (i.a / strength).min(1.0),
        ..i
    });
    let bits = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    let key = whole.map(|i| bits(i.r) << 24 | bits(i.g) << 16 | bits(i.b) << 8 | bits(i.a));
    (key, whole, strength)
}

/// A petal, cut once for about this size.
#[derive(Clone)]
struct Leaf {
    size: f32,
    body: ID2D1GeometryRealization,
    edge: ID2D1GeometryRealization,
}

/// How large the engraving was cut.
const ROSE: f32 = 100.0;

/// The graphics card, ready to draw. Let go of when no file manager is open.
struct Card {
    gpu: ID3D11Device,
    context: ID2D1DeviceContext1,
    brush: ID2D1SolidColorBrush,
    factory: ID2D1Factory,
    ends: ID2D1StrokeStyle,
    /// The engraving, cut once and kept.
    rose: Option<ID2D1GeometryRealization>,
    leaf: Option<Leaf>,
    /// Colours that run into each other, mixed once and used again. With the
    /// frame each was last needed in.
    washes: HashMap<[u32; 2], (ID2D1LinearGradientBrush, u32)>,
    glazes: HashMap<[u32; 2], (ID2D1RadialGradientBrush, u32)>,
    shine: Option<(u32, ID2D1LinearGradientBrush)>,
    /// Pictures already on the card, and the frame each was last drawn in.
    pictures: HashMap<u64, (ID2D1Bitmap1, u32)>,
    round: u32,
}

impl Card {
    fn new() -> Result<Self> {
        unsafe {
            let mut gpu: Option<ID3D11Device> = None;
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
            let mut made = Ok(());
            for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                let out = Some(&mut gpu as *mut _);
                made = D3D11CreateDevice(
                    None,
                    kind,
                    HMODULE::default(),
                    flags,
                    None,
                    D3D11_SDK_VERSION,
                    out,
                    None,
                    None,
                );
                if made.is_ok() {
                    break;
                }
            }
            made?;
            let gpu = gpu.unwrap();
            let device = D2D1CreateDevice(&gpu.cast::<IDXGIDevice>()?, None)?;
            let context: ID2D1DeviceContext1 = device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?.cast()?;
            context.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = context.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
            let factory = device.GetFactory()?;
            let ends = factory.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    dashCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    miterLimit: 1.0,
                    ..Default::default()
                },
                None,
            )?;
            let mut card = Card {
                gpu,
                context,
                brush,
                factory,
                ends,
                rose: None,
                leaf: None,
                washes: HashMap::new(),
                glazes: HashMap::new(),
                shine: None,
                pictures: HashMap::new(),
                round: 0,
            };
            // Now, and not in the first moment of an opening panel.
            let _ = card.rose();
            Ok(card)
        }
    }

    unsafe fn stops(&self, stops: &[(f32, Ink)]) -> Result<ID2D1GradientStopCollection> {
        let stops: Vec<_> = stops
            .iter()
            .map(|(position, i)| D2D1_GRADIENT_STOP {
                position: *position,
                color: D2D1_COLOR_F {
                    r: i.r,
                    g: i.g,
                    b: i.b,
                    a: i.a,
                },
            })
            .collect();
        ID2D1RenderTarget::CreateGradientStopCollection(&self.context, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
    }

    unsafe fn wash(&mut self, from: Ink, to: Ink) -> Result<ID2D1LinearGradientBrush> {
        let (key, [from, to], strength) = mixture(from, to);
        if let Some((wash, seen)) = self.washes.get_mut(&key) {
            *seen = self.round;
            wash.SetOpacity(strength);
            return Ok(wash.clone());
        }
        let shape = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default();
        let stops = self.stops(&[(0.0, from), (1.0, to)])?;
        let wash = self.context.CreateLinearGradientBrush(&shape, None, &stops)?;
        wash.SetOpacity(strength);
        self.washes.insert(key, (wash.clone(), self.round));
        Ok(wash)
    }

    unsafe fn round_wash(&mut self, from: Ink, to: Ink) -> Result<ID2D1RadialGradientBrush> {
        let (key, [from, to], strength) = mixture(from, to);
        if let Some((wash, seen)) = self.glazes.get_mut(&key) {
            *seen = self.round;
            wash.SetOpacity(strength);
            return Ok(wash.clone());
        }
        let shape = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES::default();
        let stops = self.stops(&[(0.0, from), (1.0, to)])?;
        let wash = self.context.CreateRadialGradientBrush(&shape, None, &stops)?;
        wash.SetOpacity(strength);
        self.glazes.insert(key, (wash.clone(), self.round));
        Ok(wash)
    }

    /// Bright through the middle, where the engraving throws the light back.
    unsafe fn shine(&mut self, ink: Ink) -> Result<ID2D1LinearGradientBrush> {
        let ([key, _], [ink, _], strength) = mixture(ink, ink);
        if let Some((_, shine)) = self.shine.as_ref().filter(|s| s.0 == key) {
            shine.SetOpacity(strength);
            return Ok(shine.clone());
        }
        let stops = self.stops(&[
            (0.0, ink.fade(0.24)),
            (0.26, ink.fade(0.10)),
            (0.5, ink),
            (0.74, ink.fade(0.10)),
            (1.0, ink.fade(0.24)),
        ])?;
        let shape = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default();
        let shine = self.context.CreateLinearGradientBrush(&shape, None, &stops)?;
        shine.SetOpacity(strength);
        self.shine = Some((key, shine.clone()));
        Ok(shine)
    }

    /// Lines that run outwards in waves, each a little further round than the last.
    unsafe fn rose(&mut self) -> Result<ID2D1GeometryRealization> {
        if let Some(rose) = &self.rose {
            return Ok(rose.clone());
        }
        const LINES: u32 = 108;
        const STEPS: u32 = 26;
        let shape = self.factory.CreatePathGeometry()?;
        let pen = shape.Open()?;
        for line in 0..LINES {
            let angle = line as f32 / LINES as f32 * std::f32::consts::TAU;
            let at = |step: u32| {
                let t = step as f32 / STEPS as f32;
                let r = ROSE * (0.47 + 0.52 * t);
                let a = angle + 0.075 * (t * std::f32::consts::TAU * 1.5).sin();
                Vector2 {
                    x: r * a.sin(),
                    y: -r * a.cos(),
                }
            };
            pen.BeginFigure(at(0), D2D1_FIGURE_BEGIN_HOLLOW);
            for step in 1..=STEPS {
                pen.AddLine(at(step));
            }
            pen.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        pen.Close()?;
        let rose = self.context.CreateStrokedGeometryRealization(&shape, 0.1, 0.95, None)?;
        self.rose = Some(rose.clone());
        Ok(rose)
    }

    /// Full at the shoulders and drawn in below the tip, as in old illuminations.
    unsafe fn petal(&mut self, r: f32) -> Result<Leaf> {
        let size = r * 0.225;
        if let Some(leaf) = self.leaf.as_ref().filter(|l| (0.8..1.25).contains(&(l.size / size))) {
            return Ok(leaf.clone());
        }
        // Around it is wider than at its foot, as the circle is.
        let at = |t: f32, up: f32| Vector2 {
            x: (t - 0.5) * (1.0 + 0.225 * up) * size,
            y: up * size,
        };
        let curve = |a, b, c| D2D1_BEZIER_SEGMENT {
            point1: a,
            point2: b,
            point3: c,
        };
        let shape = self.factory.CreatePathGeometry()?;
        let pen = shape.Open()?;
        pen.BeginFigure(at(0.10, 0.0), D2D1_FIGURE_BEGIN_FILLED);
        pen.AddBezier(&curve(at(0.0, 0.16), at(-0.01, 0.52), at(0.16, 0.68)));
        pen.AddBezier(&curve(at(0.30, 0.80), at(0.44, 0.80), at(0.5, 1.0)));
        pen.AddBezier(&curve(at(0.56, 0.80), at(0.70, 0.80), at(0.84, 0.68)));
        pen.AddBezier(&curve(at(1.01, 0.52), at(1.0, 0.16), at(0.90, 0.0)));
        pen.EndFigure(D2D1_FIGURE_END_CLOSED);
        pen.Close()?;
        let leaf = Leaf {
            size,
            body: self.context.CreateFilledGeometryRealization(&shape, 0.05)?,
            edge: self.context.CreateStrokedGeometryRealization(&shape, 0.05, 0.9, None)?,
        };
        self.leaf = Some(leaf.clone());
        Ok(leaf)
    }

    unsafe fn arc(&self, x: f32, y: f32, r: f32, from: f32, sweep: f32) -> Result<ID2D1PathGeometry> {
        let on = |angle: f32| Vector2 {
            x: x + r * angle.sin(),
            y: y - r * angle.cos(),
        };
        let shape = self.factory.CreatePathGeometry()?;
        let pen = shape.Open()?;
        pen.BeginFigure(on(from), D2D1_FIGURE_BEGIN_HOLLOW);
        pen.AddArc(&D2D1_ARC_SEGMENT {
            point: on(from + sweep),
            size: D2D_SIZE_F { width: r, height: r },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: if sweep > std::f32::consts::PI {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            },
        });
        pen.EndFigure(D2D1_FIGURE_END_OPEN);
        pen.Close()?;
        Ok(shape)
    }

    unsafe fn picture(&mut self, pic: &Pic) -> Result<ID2D1Bitmap1> {
        if let Some((bitmap, seen)) = self.pictures.get_mut(&pic.id) {
            *seen = self.round;
            return Ok(bitmap.clone());
        }
        let size = D2D_SIZE_U {
            width: pic.w,
            height: pic.h,
        };
        let shape = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let bits = Some(pic.bits.as_ptr().cast());
        let bitmap = self.context.CreateBitmap(size, bits, pic.w * 4, &shape)?;
        self.pictures.insert(pic.id, (bitmap.clone(), self.round));
        Ok(bitmap)
    }

    /// Pictures nobody looked at for a second make room.
    fn forget(&mut self) {
        let round = self.round;
        self.pictures.retain(|_, (_, seen)| round.wrapping_sub(*seen) < 200);
        if self.washes.len() + self.glazes.len() > 160 {
            self.washes.retain(|_, (_, seen)| round.wrapping_sub(*seen) < 20);
            self.glazes.retain(|_, (_, seen)| round.wrapping_sub(*seen) < 20);
        }
    }
}

/// A transparent sheet over part of the desktop.
pub struct Sheet {
    card: Card,
    chain: IDXGISwapChain2,
    pub ready: HANDLE,
    size: (u32, u32),
    _layers: (IDCompositionDevice, IDCompositionTarget, IDCompositionVisual),
}

const CHAIN: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;

impl Sheet {
    pub fn new(window: HWND, size: (u32, u32)) -> Result<Self> {
        unsafe {
            let card = Card::new()?;
            let dxgi: IDXGIDevice = card.gpu.cast()?;
            let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let chain = factory.CreateSwapChainForComposition(
                &card.gpu,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: size.0,
                    Height: size.1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 3,
                    Scaling: DXGI_SCALING_STRETCH,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                    Flags: CHAIN.0 as u32,
                    ..Default::default()
                },
                None,
            )?;
            let chain: IDXGISwapChain2 = chain.cast()?;
            chain.SetMaximumFrameLatency(1)?;
            let layers: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let target = layers.CreateTargetForHwnd(window, true)?;
            let visual = layers.CreateVisual()?;
            visual.SetContent(&chain)?;
            target.SetRoot(&visual)?;
            layers.Commit()?;
            Ok(Sheet {
                card,
                ready: chain.GetFrameLatencyWaitableObject(),
                chain,
                size,
                _layers: (layers, target, visual),
            })
        }
    }

    pub fn resize(&mut self, size: (u32, u32)) -> Result<()> {
        if size != self.size {
            unsafe {
                self.chain
                    .ResizeBuffers(0, size.0, size.1, DXGI_FORMAT_UNKNOWN, CHAIN)?
            };
            self.size = size;
        }
        Ok(())
    }

    /// Draws one frame. An error means the graphics card went away and a new sheet is needed.
    pub fn show(&mut self, words: &mut Words, ops: &[Op], origin: (f32, f32)) -> Result<()> {
        let on = &self.card.context.clone();
        unsafe {
            let surface: IDXGISurface = self.chain.GetBuffer(0)?;
            let target = on.CreateBitmapFromDxgiSurface(&surface, Some(&bitmap(true)))?;
            on.SetTarget(&target);
            on.BeginDraw();
            on.Clear(Some(&D2D1_COLOR_F::default()));
            paint(&mut self.card, words, ops, origin);
            let drawn = on.EndDraw(None, None);
            on.SetTarget(None);
            drawn?;
            self.chain.Present(1, DXGI_PRESENT(0)).ok()
        }
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.ready);
        }
    }
}

/// Draws without a window and hands back the pixels, for looking at a moment closely.
pub fn picture(words: &mut Words, ops: &[Op], origin: (f32, f32), size: (u32, u32), ground: Ink) -> Result<Vec<u8>> {
    unsafe {
        let mut card = Card::new()?;
        let on = &card.context.clone();
        let area = D2D_SIZE_U {
            width: size.0,
            height: size.1,
        };
        let target = on.CreateBitmap(area, None, 0, &bitmap(true))?;
        on.SetTarget(&target);
        on.BeginDraw();
        on.Clear(Some(&D2D1_COLOR_F {
            r: ground.r,
            g: ground.g,
            b: ground.b,
            a: ground.a,
        }));
        paint(&mut card, words, ops, origin);
        on.EndDraw(None, None)?;
        let copy = on.CreateBitmap(area, None, 0, &bitmap(false))?;
        copy.CopyFromBitmap(None, &target, None)?;
        let map = copy.Map(D2D1_MAP_OPTIONS_READ)?;
        let mut out = Vec::with_capacity((size.0 * size.1 * 4) as usize);
        for y in 0..size.1 {
            let line = std::slice::from_raw_parts(map.bits.add((y * map.pitch) as usize), size.0 as usize * 4);
            out.extend(line.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
        }
        copy.Unmap()?;
        Ok(out)
    }
}
