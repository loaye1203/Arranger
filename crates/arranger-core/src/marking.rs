//! Planar marking. Resolve text and world transforms before flattening in mm.
use crate::{
    Document, Error, Geometry, Result,
    command::{ExportFormat, Notice},
};
use kurbo::{PathEl, Point};
use std::{
    collections::HashSet,
    fmt::Write,
    path::{Path, PathBuf},
};

struct Shape {
    paths: Vec<Vec<Point>>,
    fill: Option<u32>,
    stroke: Option<u32>,
    winding: bool,
    width: f64,
}

fn color(value: &str) -> Result<Option<u32>> {
    if value == "none" {
        return Ok(None);
    }
    let [r, g, b, a] = crate::paint::parse(value)?.rgba();
    match a {
        0 => Ok(None),
        255 => Ok(Some(u32::from_le_bytes([r, g, b, 0]))),
        _ => Err(Error::new("MARKING_ALPHA", "Marking requires opaque colors")),
    }
}

pub(crate) fn write(
    doc: &Document,
    page_id: &str,
    format: ExportFormat,
    ids: Option<&[String]>,
    path: &Path,
    overwrite: bool,
) -> Result<(PathBuf, Vec<Notice>)> {
    let plt = matches!(format, ExportFormat::Plt);
    let ext = if plt { "plt" } else { "wmf" };
    if path.extension().and_then(|s| s.to_str()).is_none_or(|s| !s.eq_ignore_ascii_case(ext)) {
        return Err(Error::new("INVALID_PATH", format!("Expected .{ext}")));
    }
    let page = doc.page(page_id)?;
    let mut selected = HashSet::new();
    if let Some(ids) = ids {
        if ids.is_empty() {
            return Err(Error::new("INVALID_SELECTION", "Select at least one object"));
        }
        for id in ids {
            if doc.object(id)?.page_id != page_id || !selected.insert(id.as_str()) {
                return Err(Error::new("INVALID_SELECTION", "Select unique objects on the export page"));
            }
        }
    }
    let mut shapes = vec![];
    let mut warnings = vec![];
    // Traverse in paint order. A group and its selected children must never mark twice.
    let children = doc.children_by_parent();
    let mut stack: Vec<_> = doc
        .objects
        .iter()
        .rev()
        .filter(|o| o.page_id == page_id && o.parent_id.is_none())
        .map(|o| (o, ids.is_none(), false))
        .collect();
    while let Some((o, included, unsupported)) = stack.pop() {
        if !o.visible || o.style.opacity == 0. {
            continue;
        }
        let included = included || selected.contains(o.id.as_str());
        let unsupported = unsupported || o.clip.is_some() || o.style.opacity != 1.;
        if matches!(o.geometry, Geometry::Group) {
            if let Some(list) = children.get(o.id.as_str()) {
                stack.extend(list.iter().rev().map(|&child| (child, included, unsupported)));
            }
            continue;
        }
        if !included {
            continue;
        }
        if unsupported || matches!(o.geometry, Geometry::Image { .. }) {
            return Err(Error::new(
                "MARKING_UNSUPPORTED",
                format!("{}: images, clipping and opacity cannot be marked", o.id),
            ));
        }
        let fill = color(&o.style.fill)?;
        let stroke = if o.style.stroke_width_mm > 0. { color(&o.style.stroke)? } else { None };
        if fill.is_none() && stroke.is_none() {
            continue;
        }
        let geometry = if matches!(o.geometry, Geometry::Text { .. }) {
            let layout = crate::text::layout(doc, o)?;
            if !layout.outline_supported || layout.missing_glyphs || layout.overflow {
                return Err(Error::new("MARKING_TEXT", format!("{}: cannot outline complete text", o.id)));
            }
            warnings.extend(layout.warnings.iter().cloned());
            doc.world_transform(o)? * layout.outline.clone()
        } else {
            doc.page_vector_path(o)?
        };
        if !plt && let Some(rgb) = stroke {
            wmf_shapes(doc, o, geometry, fill, rgb, &mut shapes)?;
            continue;
        }
        let paths = flatten(geometry);
        if !paths.is_empty() {
            shapes.push(Shape { paths, fill, stroke, width: 0., winding: o.fill_rule().is_nonzero() })
        }
    }
    if shapes.is_empty() {
        return Err(Error::new("MARKING_EMPTY", "No visible vector contours to export"));
    }
    let data = if plt { hpgl(&shapes, page.height_mm)? } else { wmf(&shapes)? };
    Ok((crate::native::write_export(path, &data, overwrite)?, warnings))
}

fn flatten(geometry: kurbo::BezPath) -> Vec<Vec<Point>> {
    let mut paths: Vec<Vec<Point>> = vec![];
    kurbo::flatten(geometry, 0.01, |el| match el {
        PathEl::MoveTo(p) => paths.push(vec![p]),
        PathEl::LineTo(p) => paths.last_mut().unwrap().push(p),
        PathEl::ClosePath => {
            let line = paths.last_mut().unwrap();
            line.push(line[0]);
        }
        _ => unreachable!(),
    });
    paths.retain(|p| p.len() > 1);
    paths
}

// A WMF pen has one scalar width. Expand non-circular pens in their own
// coordinate system before mapping the resulting polygons to the page.
fn wmf_shapes(
    doc: &Document, o: &crate::Object, geometry: kurbo::BezPath, fill: Option<u32>,
    rgb: u32, shapes: &mut Vec<Shape>,
) -> Result<()> {
    use kurbo::{Cap, Join, Stroke, StrokeOpts};
    let style = &o.style;
    let world = doc.world_transform(o)?;
    let basis = if style.stroke_scale_with_object { world } else { style.page_pen_basis() };
    let [a, b, c, d, _, _] = basis.as_coeffs();
    let scale = a.hypot(b);
    let uniform = (scale - c.hypot(d)).abs() <= scale * 1e-9 && (a * c + b * d).abs() <= scale * scale*1e-9;
    let width = scale * style.stroke_width_mm;
    if !width.is_finite() || !basis.determinant().is_finite() || basis.determinant() == 0. {
        return Err(range());
    }
    // CorelDRAW 2019: 0.3527 mm is a pen, 0.3528 mm is an area.
    let pen = uniform && width < 25.4 / 72.;
    let winding = o.fill_rule().is_nonzero();
    if pen || fill.is_some() {
        let mut paths = if matches!(o.geometry, Geometry::Ellipse) {
            ellipse_paths(o.width_mm, o.height_mm, 0., world)?
        } else {
            flatten(geometry.clone())
        };
        if !pen {
            // Open paths have no fill. Do not add a second hairline over the expanded stroke.
            paths.retain(|p| p.first() == p.last());
        }
        if !paths.is_empty() {
            shapes.push(Shape { paths, fill, stroke: pen.then_some(rgb), winding, width });
        }
    }
    if pen {
        return Ok(());
    }
    let local_width = style.stroke_width_mm;
    let tolerance = 0.002 / scale.max(c.hypot(d)).max(1.);
    let paths = match &o.geometry {
        Geometry::Rect { radius_mm } if *radius_mm == 0. && style.stroke_scale_with_object
            && style.stroke_linejoin == crate::LineJoin::Miter
            && style.stroke_miterlimit >= std::f64::consts::SQRT_2
            && local_width < o.width_mm.min(o.height_mm) => {
            rect_outline(o.width_mm, o.height_mm, local_width, world)
        }
        Geometry::Ellipse if style.stroke_scale_with_object
            && local_width < o.width_mm.min(o.height_mm).powi(2) / o.width_mm.max(o.height_mm) => {
            ellipse_paths(o.width_mm, o.height_mm, local_width, world)?
        }
        _ => {
            let mut stroke = Stroke::new(local_width);
            stroke.start_cap = match style.stroke_linecap {
                crate::LineCap::Butt => Cap::Butt,
                crate::LineCap::Square => Cap::Square,
                crate::LineCap::Round => Cap::Round,
            };
            stroke.end_cap = stroke.start_cap;
            stroke.join = match style.stroke_linejoin {
                crate::LineJoin::Round => Join::Round,
                crate::LineJoin::Bevel => Join::Bevel,
                crate::LineJoin::Miter => Join::Miter,
            };
            stroke.miter_limit = style.stroke_miterlimit;
            let source = basis.inverse() * geometry;
            flatten(basis * kurbo::stroke(source.iter(), &stroke, &StrokeOpts::default(), tolerance))
        }
    };
    if paths.is_empty() || paths.iter().any(|p| p.first() != p.last()) {
        return Err(range());
    }
    shapes.push(Shape { paths, fill: Some(rgb), stroke: None, winding: true, width: 0. });
    Ok(())
}

// Corel exports the four straight edges and four outside corners as
// overlapping, consistently wound polygons. The centre stays unpainted.
fn rect_outline(w: f64, h: f64, width: f64, m: kurbo::Affine) -> Vec<Vec<Point>> {
    let r = width / 2.;
    [
        (0., -r, w, r), (w, -r, w + r, 0.),
        (w - r, 0., w + r, h), (w, h, w + r, h + r),
        (0., h - r, w, h + r), (-r, h, 0., h + r),
        (-r, 0., r, h), (-r, -r, 0., 0.),
    ]
    .into_iter()
    .map(|(l, t, r, b)| [(l, t), (r, t), (r, b), (l, b), (l, t)].map(|p| m * Point::from(p)).to_vec())
    .collect()
}

// Corel's 40 x 20 mm ellipse has 128 nodes for a pen and eight 66-node
// strips for a broad outline. Subdivide further for larger page spans.
fn ellipse_paths(w: f64, h: f64, width: f64, m: kurbo::Affine) -> Result<Vec<Vec<Point>>> {
    let (rx, ry) = (w / 2., h / 2.);
    let [a, b, c, d, _, _] = m.as_coeffs();
    let radius = (rx * a.hypot(b)).hypot(ry * c.hypot(d));
    let minimum = if width == 0. { 16. } else { 32. };
    let n = ((radius / 0.02).sqrt() * std::f64::consts::FRAC_PI_8).ceil().max(minimum) as usize;
    if n > 8191 {
        return Err(range());
    }
    let point = |i: usize, sign: f64| {
        let angle = (i % (8 * n)) as f64 / n as f64 * std::f64::consts::FRAC_PI_4;
        let (s, c) = angle.sin_cos();
        let normal = kurbo::Vec2::new(ry * c, rx * s).normalize();
        m * (Point::new(rx + rx * c, ry + ry * s) + normal * (sign * width / 2.))
    };
    if width == 0. {
        return Ok(vec![(0..=8 * n).map(|i| point(i, 0.)).collect()]);
    }
    Ok((0..8)
        .map(|q| {
            let steps = q * n..=(q + 1) * n;
            let mut p: Vec<_> = steps.clone().map(|i| point(i, 1.)).chain(steps.rev().map(|i| point(i, -1.))).collect();
            p.push(p[0]);
            p
        })
        .collect())
}
fn range() -> Error {
    Error::new("MARKING_RANGE", "Geometry exceeds the marking format range or collapses at output precision")
}
fn quantize(line: &[Point], origin: Point, scale: f64, flip: bool) -> Result<Vec<(i32, i32)>> {
    let mut out = vec![];
    for p in line {
        let x = ((p.x - origin.x) * scale).round();
        let y = ((p.y - origin.y) * scale).round();
        let limit = if flip { i32::MAX as f64 } else { i16::MAX as f64 };
        if !x.is_finite() || !y.is_finite() || x.abs() > limit || y.abs() > limit {
            return Err(range());
        }
        let pair = (x as i32, if flip { -(y as i32) } else { y as i32 });
        if out.last() != Some(&pair) {
            out.push(pair)
        }
    }
    if out.len() < 2
        || (line.first() == line.last()) != (out.first() == out.last())
        || (out.first() == out.last() && out.len() < 4)
    {
        return Err(range());
    }
    Ok(out)
}

fn hpgl(shapes: &[Shape], height: f64) -> Result<Vec<u8>> {
    // HP-GL plotter units: 1016 per inch, y up from page bottom.
    let mut data = String::from("IN;PA;SP1;\r\n");
    for line in shapes.iter().flat_map(|s| &s.paths) {
        let points = quantize(line, Point::new(0., height), 40., true)?;
        for (i, (x, y)) in points.iter().enumerate() {
            write!(data, "{}{},{};", if i == 0 { "PU" } else { "PD" }, x, y).unwrap();
        }
        data.push_str("PU;\r\n");
    }
    data.push_str("SP0;\r\n");
    Ok(data.into_bytes())
}

// WMF sizes are WORD counts, including the size and function fields.
#[derive(Default)]
struct Records {
    words: Vec<u16>,
    largest: u32,
}
impl Records {
    fn add(&mut self, opcode: u16, args: &[u16]) {
        let size = args.len() as u32 + 3;
        self.largest = self.largest.max(size);
        self.words.extend([size as u16, (size >> 16) as u16, opcode]);
        self.words.extend_from_slice(args);
    }
}
fn wmf(shapes: &[Shape]) -> Result<Vec<u8>> {
    let mut bounds = kurbo::Rect::from_points(shapes[0].paths[0][0], shapes[0].paths[0][0]);
    for p in shapes.iter().flat_map(|s| s.paths.iter().flatten()) {
        bounds = bounds.union_pt(*p)
    }
    let span = bounds.width().max(bounds.height());
    let inch = [2540u16, 1270, 1016, 508, 254]
        .into_iter()
        .find(|&u| span * f64::from(u) / 25.4 <= 32767.)
        .ok_or_else(range)?;
    let scale = f64::from(inch) / 25.4;
    let w = (bounds.width() * scale).round().max(1.) as u16;
    let h = (bounds.height() * scale).round().max(1.) as u16;
    // Refine logical coordinates independently of the physical placeable header.
    // Whole multiples preserve its aspect ratio and the existing size precision.
    let factor = if shapes.iter().any(|s| s.stroke.is_some()) {
        (32767 / (span * scale).ceil().max(1.) as u16).clamp(1, 100)
    } else {
        1
    };
    let scale = scale * f64::from(factor);
    let mut rec = Records::default();
    rec.add(0x0103, &[8]); // MM_ANISOTROPIC
    rec.add(0x020b, &[0, 0]);
    rec.add(0x020c, &[h * factor, w * factor]);
    rec.add(0x02fa, &[5, 0, 0, 0, 0]); // null pen, handle 0
    rec.add(0x02fc, &[1, 0, 0, 0]); // hollow brush, handle 1
    rec.add(0x012d, &[0]);
    rec.add(0x012d, &[1]);
    for s in shapes {
        let lines = s.paths.iter().map(|p| quantize(p, bounds.origin(), scale, false)).collect::<Result<Vec<_>>>()?;
        // A filled compound path needs one POLYPOLYGON to keep counters/holes.
        if let Some(rgb) = s.fill {
            let polygons: Vec<_> = lines.iter().filter(|p| p.first() == p.last()).collect();
            if !polygons.is_empty() {
                rec.add(0x0106, &[if s.winding { 2 } else { 1 }]);
                rec.add(0x02fc, &[0, rgb as u16, (rgb >> 16) as u16, 0]);
                rec.add(0x012d, &[2]);
                let mut args = vec![u16::try_from(polygons.len()).map_err(|_| range())?];
                for p in &polygons {
                    args.push(u16::try_from(p.len()).map_err(|_| range())?)
                }
                for p in polygons {
                    for &(x, y) in p {
                        args.extend([x as u16, y as u16])
                    }
                }
                if args[0] == 1 {
                    rec.add(0x0324, &args[1..]);
                } else {
                    rec.add(0x0538, &args);
                }
                rec.add(0x012d, &[1]);
                rec.add(0x01f0, &[2]);
            }
        }
        // An open path with only a fill still marks its centre as a hairline.
        if s.stroke.is_none() && lines.iter().all(|p| p.first() == p.last()) {
            continue;
        }
        let rgb = s.stroke.or(s.fill).unwrap();
        let pen = (s.width * scale).round();
        if pen > f64::from(i16::MAX) {
            return Err(range());
        }
        rec.add(0x02fa, &[0, pen as u16, 0, rgb as u16, (rgb >> 16) as u16]);
        rec.add(0x012d, &[2]);
        for p in &lines {
            if s.stroke.is_none() && p.first() == p.last() {
                continue;
            }
            let mut args = vec![u16::try_from(p.len()).map_err(|_| range())?];
            for &(x, y) in p {
                args.extend([x as u16, y as u16])
            }
            rec.add(if p.first() == p.last() { 0x0324 } else { 0x0325 }, &args);
        }
        rec.add(0x012d, &[0]);
        rec.add(0x01f0, &[2]);
    }
    rec.add(0, &[]);
    let size = u32::try_from(rec.words.len() + 9).map_err(|_| range())?;
    let mut words = vec![0xcdd7, 0x9ac6, 0, 0, 0, w, h, inch, 0, 0];
    words.push(words.iter().fold(0, |a, b| a ^ b));
    words.extend([
        1,
        9,
        0x0300,
        size as u16,
        (size >> 16) as u16,
        3,
        rec.largest as u16,
        (rec.largest >> 16) as u16,
        0,
    ]);
    words.extend(rec.words);
    Ok(words.into_iter().flat_map(u16::to_le_bytes).collect())
}
