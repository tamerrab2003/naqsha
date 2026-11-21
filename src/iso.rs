//! The isometric look: the page seen from above at an angle, shapes standing on it as blocks.
//!
//! It is a way of drawing the page, not a different diagram: every shape keeps its place, size
//! and links on the flat page, and the isometric picture is made from them each time. A point
//! (x, y) on the page at height z lands at ((x − y)·cos 30°, (x + y)·sin 30° − z), turned about
//! the middle of the content so the picture stays where the diagram is. Editing happens on the
//! flat view; the canvas, Present, image and video exports draw this picture when a page has it on.
use crate::geom::{self, l2w};
use crate::library::{self, PK};
use crate::model::*;
use crate::render::{self, Ctx, View};
use crate::theme::Pal;
use egui::epaint::{PathShape, PathStroke};
use egui::{pos2, vec2, Color32, Mesh, Pos2, Rect, Shape as EShape, Stroke, Vec2};

const COS: f32 = 0.866_025_4;
const SIN: f32 = 0.5;
/// The paper the isometric page is drawn on, and the ink its outlines are drawn in.
pub const PAPER: Col = Col([244, 235, 224, 255]);
const INK: Color32 = Color32::from_rgb(46, 40, 36);
/// Height of a flat tile under an icon, and of a container's thin plate.
const TILE: f32 = 12.0;
const PLATE: f32 = 3.0;

/// The point everything turns about: the middle of the flat content.
pub fn pivot(page: &Page) -> Pos2 {
    geom::content_bounds(page).map(|r| r.center()).unwrap_or(pos2(page.width / 2.0, page.height / 2.0))
}

fn cpos(s: &Shape) -> Pos2 { let (x, y) = s.center(); pos2(x, y) }

/// A page point at height `z`, as drawn.
pub fn proj(c: Pos2, p: Pos2, z: f32) -> Pos2 {
    let d = p - c;
    pos2(c.x + (d.x - d.y) * COS, c.y + (d.x + d.y) * SIN - z)
}

/// How tall a shape stands: its own height, or one that suits its size.
pub fn height(s: &Shape) -> f32 {
    if let Some(h) = s.style.depth { return h.max(0.0); }
    if library::is_container(&s.kind) { PLATE } else if icon_like(s) { TILE } else { (s.w.min(s.h) * 0.22).clamp(10.0, 26.0) }
}

/// Icons with their name underneath (pipeline steps, cloud services): they stand upright on a
/// tile instead of being pushed up into a block shaped like the icon.
fn icon_like(s: &Shape) -> bool {
    if library::is_symbol(&s.kind) { return true; }
    if library::is_container(&s.kind) || s.text.is_empty() { return false; }
    library::shape_text_box(s).rect.min.y >= s.h * 0.85
}

/// The box a shape takes up in the picture, standing: its block, and an icon over its tile.
fn standing_box(s: &Shape, c: Pos2) -> Rect {
    let h = height(s);
    let bb = if icon_like(s) { tile_rect(s) } else { geom::bbox(s) };
    let mut r = Rect::NOTHING;
    for q in [bb.left_top(), bb.right_top(), bb.right_bottom(), bb.left_bottom()] { r.extend_with(proj(c, q, 0.0)); r.extend_with(proj(c, q, h)); }
    // the icon: 0.64 of the shape, its foot a little in front of the tile's middle
    if icon_like(s) { r.extend_with(proj(c, cpos(s), h) - vec2(0.0, s.h * 0.64 * 0.86)); }
    r
}

/// Where the way from `from` to `to` (inside `r`) crosses the edge of `r` (None if `from` is inside).
fn edge_hit(r: Rect, from: Pos2, to: Pos2) -> Option<Pos2> {
    if r.contains(from) { return None; }
    let d = to - from;
    let mut t_best = None::<f32>;
    for (t, ok) in [
        ((r.min.x - from.x) / d.x, d.x != 0.0), ((r.max.x - from.x) / d.x, d.x != 0.0),
        ((r.min.y - from.y) / d.y, d.y != 0.0), ((r.max.y - from.y) / d.y, d.y != 0.0),
    ] {
        if !ok || !(0.0..=1.0).contains(&t) { continue; }
        let q = from + d * t;
        if q.x >= r.min.x - 0.01 && q.x <= r.max.x + 0.01 && q.y >= r.min.y - 0.01 && q.y <= r.max.y + 0.01 {
            t_best = Some(t_best.map_or(t, |b: f32| b.min(t)));
        }
    }
    t_best.map(|t| from + d * t)
}

/// How close a line comes to a box (0 when it crosses it).
fn rect_dist(r: Rect, line: &[Pos2]) -> f32 {
    let mut d = f32::MAX;
    for w in line.windows(2) {
        let n = (((w[1] - w[0]).length() / 4.0).ceil() as usize).max(1);
        for i in 0..=n {
            let q = w[0] + (w[1] - w[0]) * (i as f32 / n as f32);
            let dx = (r.min.x - q.x).max(q.x - r.max.x).max(0.0);
            let dy = (r.min.y - q.y).max(q.y - r.max.y).max(0.0);
            d = d.min((dx * dx + dy * dy).sqrt());
        }
    }
    d
}

/// The longest stretch of a line that is clear of the boxes (where its label can sit).
fn clear_run(line: &[Pos2], boxes: &[Rect]) -> Vec<Pos2> {
    let mut pts = vec![];
    for w in line.windows(2) {
        let n = (((w[1] - w[0]).length() / 4.0).ceil() as usize).max(1);
        for i in 0..n { pts.push(w[0] + (w[1] - w[0]) * (i as f32 / n as f32)); }
    }
    if let Some(l) = line.last() { pts.push(*l); }
    let free = |q: &Pos2| !boxes.iter().any(|b| b.expand(6.0).contains(*q));
    let (mut best, mut cur): (Vec<Pos2>, Vec<Pos2>) = (vec![], vec![]);
    for q in pts {
        if free(&q) { cur.push(q); } else { if cur.len() > best.len() { best = std::mem::take(&mut cur); } cur.clear(); }
    }
    if cur.len() > best.len() { best = cur; }
    if best.len() >= 2 { best } else { line.to_vec() }
}

/// The tile under an icon, on the page, and how round its corners are.
fn tile_rect(s: &Shape) -> Rect { geom::bbox(s) }
fn tile_radius(r: Rect) -> f32 { (r.width().min(r.height()) * 0.16).clamp(4.0, 16.0) }

/// Shapes that are only text, or only lines, lie flat on the page.
fn lies_flat(s: &Shape) -> bool {
    library::is_textlike(&s.kind) || s.kind == "image" || s.style.fill.is_some_and(|f| f.0[3] == 0) || !library::shape_parts(s).iter().any(|p| p.kind == PK::Main && p.closed)
}

/// Where a flat area of the page ends up (for framing a story step on the isometric page).
pub fn rect(page: &Page, r: Rect) -> Rect {
    let c = pivot(page);
    let mut out = Rect::NOTHING;
    for p in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()] {
        out.extend_with(proj(c, p, 0.0));
        out.extend_with(proj(c, p, 30.0));
    }
    out
}

/// Text that isn't in a container (a title, a note): it keeps its place beside the picture,
/// measured from the picture's top left, instead of being carried across the tilted page.
fn free_text(page: &Page, s: &Shape) -> bool {
    library::is_textlike(&s.kind) && !page.shapes.iter().any(|o| library::is_container(&o.kind) && page.shape_shown(o) && geom::bbox(o).contains(cpos(s)))
}

/// Where free text goes: titles and notes outside every container line up, in their order on
/// the flat page, above the picture's top left. Returns each one's middle.
fn text_places(page: &Page, c: Pos2) -> std::collections::HashMap<Id, Pos2> {
    let mut pic = Rect::NOTHING;
    for s in page.shapes.iter().filter(|s| page.shape_shown(s) && !free_text(page, s)) {
        let bb = geom::bbox(s);
        for q in [bb.left_top(), bb.right_top(), bb.right_bottom(), bb.left_bottom()] { pic.extend_with(proj(c, q, 0.0)); pic.extend_with(proj(c, q, height(s))); }
        if icon_like(s) { pic.extend_with(proj(c, bb.center(), height(s)) - vec2(0.0, s.h)); }
    }
    if !pic.is_positive() { pic = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO); }
    let mut texts: Vec<&Shape> = page.shapes.iter().filter(|s| page.shape_shown(s) && free_text(page, s)).collect();
    texts.sort_by(|a, b| a.y.total_cmp(&b.y));
    let total: f32 = texts.iter().map(|s| s.h + 4.0).sum();
    let mut y = pic.min.y - total - 24.0;
    let mut out = std::collections::HashMap::new();
    for s in texts {
        out.insert(s.id, pos2(pic.min.x + s.w / 2.0, y + s.h / 2.0));
        y += s.h + 4.0;
    }
    out
}

/// The picture's box with `padding` around it (for exports).
pub fn bounds(page: &Page, padding: f32) -> Rect {
    let c = pivot(page);
    let places = text_places(page, c);
    let mut b: Option<Rect> = None;
    for s in page.shapes.iter().filter(|s| page.shape_shown(s)) {
        if free_text(page, s) {
            b = geom::rect_union(b, Rect::from_center_size(places[&s.id], vec2(s.w, s.h)));
            continue;
        }
        let h = height(s);
        let mut r = Rect::NOTHING;
        let bb = geom::bbox(s);
        for p in [bb.left_top(), bb.right_top(), bb.right_bottom(), bb.left_bottom()] {
            r.extend_with(proj(c, p, 0.0));
            r.extend_with(proj(c, p, h));
        }
        // an icon stands up off its tile, and labels hang below
        if icon_like(s) { r.extend_with(proj(c, bb.center(), h) - vec2(0.0, s.h)); }
        if !s.text.is_empty() { r = r.expand2(vec2(30.0, 24.0)); }
        b = geom::rect_union(b, r);
    }
    for cn in &page.conns { for p in geom::route(page, cn) { b = geom::rect_union(b, Rect::from_center_size(proj(c, p, 0.0), vec2(16.0, 16.0))); } }
    b.unwrap_or_else(|| rect(page, Rect::from_min_size(Pos2::ZERO, vec2(page.width, page.height)))).expand(padding)
}

/// Turn a page shown flat into an isometric one, or back (the paper comes and goes with it).
pub fn set(page: &mut Page, on: bool) {
    page.iso = on;
    if on && page.bg.is_none() { page.bg = Some(PAPER); }
    if !on && page.bg == Some(PAPER) { page.bg = None; }
}

/// Colours that read on the page: dark ink on a light page, light lines on a dark one.
fn ink_pal(pal: &Pal, page_bg: Color32) -> Pal {
    let [r, g, b, _] = page_bg.to_array();
    let light = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32 > 140.0;
    if !light { return Pal { page: page_bg, ..*pal }; }
    Pal {
        page: page_bg, dark: false,
        shape_fill: Color32::from_rgb(253, 250, 245), shape_stroke: INK, shape_text: INK,
        cont_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 90), conn: INK,
        grid_minor: Color32::from_rgba_unmultiplied(120, 100, 80, 26), grid_major: Color32::from_rgba_unmultiplied(120, 100, 80, 40),
        ..*pal
    }
}

fn shade(c: Color32, k: f32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let f = |v: u8| (v as f32 * k).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(f(r), f(g), f(b), a)
}

/// A filled area. The canvas gets a mesh (any outline fills right); an SVG gets a path.
fn fill(out: &mut Vec<EShape>, pts: &[Pos2], color: Color32, svg: bool) {
    if pts.len() < 3 || color.a() == 0 { return; }
    if svg {
        out.push(EShape::Path(PathShape { points: pts.to_vec(), closed: true, fill: color, stroke: PathStroke::NONE }));
    } else {
        let mut m = Mesh::default();
        render::fill_poly(&mut m, pts, color);
        out.push(EShape::mesh(m));
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let (a, b) = (a.to_srgba_unmultiplied(), b.to_srgba_unmultiplied());
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    // the first colour's transparency: a fading block stays as faded
    Color32::from_rgba_unmultiplied(f(0), f(1), f(2), a[3])
}

/// The part of a polygon between two heights on the screen (for gradient bands in exports).
fn clip_y(pts: &[Pos2], y0: f32, y1: f32) -> Vec<Pos2> {
    let cut = |pts: Vec<Pos2>, keep: &dyn Fn(Pos2) -> bool, at: f32| -> Vec<Pos2> {
        let mut out = vec![];
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ka, kb) = (keep(a), keep(b));
            if ka { out.push(a); }
            if ka != kb && (b.y - a.y).abs() > 1e-6 { let t = (at - a.y) / (b.y - a.y); out.push(a + (b - a) * t); }
        }
        out
    };
    let p = cut(pts.to_vec(), &|q| q.y >= y0, y0);
    cut(p, &|q| q.y <= y1, y1)
}

/// An area shaded from `top` (its highest point on the screen) to `bottom` (its lowest).
/// The canvas blends smoothly across a mesh; an SVG gets fine bands that overlap a little.
fn fill_grad(out: &mut Vec<EShape>, pts: &[Pos2], top: Color32, bottom: Color32, svg: bool) {
    if pts.len() < 3 { return; }
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
    let span = (y1 - y0).max(1e-3);
    if svg {
        let n = ((span / 3.0).ceil() as usize).clamp(1, 10);
        for i in 0..n {
            let (a, b) = (y0 + span * i as f32 / n as f32, y0 + span * (i + 1) as f32 / n as f32);
            let band = clip_y(pts, a - 0.4, b + 0.4);
            fill(out, &band, mix(top, bottom, (i as f32 + 0.5) / n as f32), true);
        }
    } else {
        let mut m = Mesh::default();
        render::fill_poly(&mut m, pts, top);
        for vx in &mut m.vertices { vx.color = mix(top, bottom, (vx.pos.y - y0) / span); }
        out.push(EShape::mesh(m));
    }
}

/// A rectangle's outline with round corners, on the page.
fn round_rect(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut pts = vec![];
    for (c, a0) in [(r.left_top() + vec2(rad, rad), 180.0f32), (r.right_top() + vec2(-rad, rad), 270.0), (r.right_bottom() - vec2(rad, rad), 0.0), (r.left_bottom() + vec2(rad, -rad), 90.0)] {
        for k in 0..=5 { let a = (a0 + k as f32 * 18.0).to_radians(); pts.push(c + vec2(a.cos(), a.sin()) * rad); }
    }
    pts
}

/// A soft shadow: the outline a few times over, each a little bigger and fainter.
fn soft_shadow(out: &mut Vec<EShape>, pts: &[Pos2], dark: bool, svg: bool) {
    if pts.len() < 3 { return; }
    let m = pts.iter().fold(Vec2::ZERO, |a, q| a + q.to_vec2()) / pts.len() as f32;
    let m = m.to_pos2();
    for (k, a) in [(1.10, 7u8), (1.06, 9), (1.02, 12), (0.98, 14)] {
        let grown: Vec<Pos2> = pts.iter().map(|q| m + (*q - m) * k).collect();
        fill(out, &grown, Color32::from_black_alpha(if dark { a * 3 } else { a }), svg);
    }
}

fn line(out: &mut Vec<EShape>, pts: Vec<Pos2>, closed: bool, st: Stroke) {
    if pts.len() < 2 || st.width <= 0.0 || st.color.a() == 0 { return; }
    out.push(EShape::Path(if closed { PathShape::closed_line(pts, PathStroke::new(st.width, st.color)) } else { PathShape::line(pts, PathStroke::new(st.width, st.color)) }));
}

/// A view that draws a shape upright, its middle at `at` (a point of the isometric picture).
fn upright(v: &View, s: &Shape, at: Pos2, k: f32) -> View {
    let z = v.zoom * k;
    View { origin: v.s(at) - cpos(s).to_vec2() * z, pan: Vec2::ZERO, zoom: z }
}

/// Everything on the page, drawn isometric, in the coordinates of `cx.view`.
/// `svg`: areas come out as paths (for exports) instead of meshes. `grid`: draw the floor's lines.
pub fn draw(cx: &Ctx, page: &Page, page_bg: Color32, fx: Option<&crate::story::Fx>, svg: bool, grid: bool) -> Vec<EShape> {
    let pal = ink_pal(cx.pal, page_bg);
    let cx = Ctx { pal: &pal, ..*cx };
    let v = cx.view;
    let z = v.zoom;
    let c = pivot(page);
    let p = |q: Pos2, h: f32| v.s(proj(c, q, h));
    let mut out: Vec<EShape> = Vec::with_capacity(1024);

    // the floor: lines along both page axes, faint, under the content
    if grid {
        let area = geom::content_bounds(page).unwrap_or(Rect::from_min_size(Pos2::ZERO, vec2(page.width, page.height))).expand(160.0);
        let step = 40.0;
        let st = Stroke::new(1.0, pal.grid_minor);
        let (x0, x1, y0, y1) = ((area.min.x / step).floor() * step, area.max.x, (area.min.y / step).floor() * step, area.max.y);
        let mut x = x0;
        while x <= x1 { out.push(EShape::line_segment([p(pos2(x, y0), 0.0), p(pos2(x, y1), 0.0)], st)); x += step; }
        let mut y = y0;
        while y <= y1 { out.push(EShape::line_segment([p(pos2(x0, y), 0.0), p(pos2(x1, y), 0.0)], st)); y += step; }
    }

    let shown: Vec<&Shape> = page.shapes.iter().filter(|s| page.shape_shown(s)).collect();
    let places = text_places(page, c);
    let depth_of = |s: &Shape| { let m = cpos(s); m.x + m.y };

    // containers first, biggest at the back: thin plates the blocks stand in
    let mut plates: Vec<&Shape> = shown.iter().copied().filter(|s| library::is_container(&s.kind)).collect();
    plates.sort_by(|a, b| (b.w * b.h).total_cmp(&(a.w * a.h)));
    for s in &plates { block(&cx, &mut out, s, c, svg); }
    for s in &plates {
        // the name sits upright at the plate's back corner
        if s.text.is_empty() { continue; }
        let bb = geom::bbox(s);
        let tag = Shape { x: bb.min.x, y: bb.min.y, w: 220.0, h: 26.0, style: Style { align: Some(HAlign::Left), valign: Some(VAlign::Middle), ..s.style.clone() }, kind: "text".into(), ..(*s).clone() };
        let at = proj(c, bb.min, height(s)) + vec2(18.0, 18.0);
        let uv = upright(&v, &tag, at + vec2(tag.w / 2.0 - 6.0, 0.0), 1.0);
        out.extend(render::text_shapes(&Ctx { view: uv, ..cx }, &tag));
    }

    // shadows on the floor, then the connectors along it
    for s in shown.iter().filter(|s| !library::is_container(&s.kind) && (icon_like(s) || !lies_flat(s))) {
        let h = height(s);
        if h <= 0.0 { continue; }
        let outlines: Vec<Vec<Pos2>> = if icon_like(s) {
            let t = tile_rect(s);
            vec![round_rect(t, tile_radius(t))]
        } else {
            library::shape_parts(s).iter().filter(|q| q.kind == PK::Main && q.closed).map(|q| q.pts.iter().map(|x| l2w(s, *x)).collect()).collect()
        };
        // straight down the picture: the same step along both page axes
        let off = vec2(1.0, 1.0) * (h * 0.3 + 3.0);
        for o in outlines {
            let pts: Vec<Pos2> = o.iter().map(|q| p(*q + off, 0.0)).collect();
            soft_shadow(&mut out, &pts, pal.dark, svg);
        }
    }
    let mut dots = vec![];
    let mut ends: Vec<(Conn, Vec<Pos2>, bool, [f32; 2])> = vec![];
    let mut lines: Vec<Vec<Pos2>> = vec![];
    for (ci, route) in render::page_routes(page) {
        let cn = &page.conns[ci];
        // an icon's connectors meet the edge of its tile (not the icon's own outline)
        let mut route = route;
        for (end, at_end) in [(&cn.to, true), (&cn.from, false)] {
            if let End::Glued { shape, .. } = end {
                if let Some(sh) = page.shape(*shape).filter(|sh| icon_like(sh)) {
                    let n = route.len();
                    if n < 2 { continue; }
                    let (tip, prev) = if at_end { (n - 1, n - 2) } else { (0, 1) };
                    if let Some(q) = edge_hit(tile_rect(sh), route[prev], cpos(sh)) { route[tip] = q; }
                }
            }
        }
        let flat: Vec<Pos2> = route.iter().map(|q| proj(c, *q, 0.0)).collect();
        if let Some((_, f)) = fx.and_then(|fx| fx.dots.iter().find(|d| d.0 == cn.id)) {
            let col = cn.style.anim_color.map(crate::theme::to_c32).unwrap_or(cx.pal.accent);
            dots.push((v.s(crate::anim::point_at(&flat, *f)), col, cn.style.width.unwrap_or(1.5)));
        }
        let drawing = fx.and_then(|fx| fx.reveal.get(&cn.id)).copied();
        let flat = match drawing { Some(f) if f <= 0.002 => continue, Some(f) => crate::anim::cut(&flat, f), None => flat };
        let mut cn2 = cn.clone();
        cn2.style.width = Some(cn.style.width.unwrap_or(1.5).max(1.6));
        // the line runs under the blocks; its arrowheads and label go on top of them (below)
        let mut line_only = cn2.clone();
        (line_only.arrow_start, line_only.arrow_end) = (Arrow::None, Arrow::None);
        render::draw_conn(&cx, &mut out, &line_only, flat.clone(), page_bg, false);
        lines.push(flat.clone());
        // an end on the far side of a block meets the top of it (the floor there is hidden)
        let lift = |end: &End, tip: Option<&Pos2>| -> f32 {
            let (End::Glued { shape, .. }, Some(tip)) = (end, tip) else { return 0.0 };
            let Some(sh) = page.shape(*shape).filter(|sh| !library::is_container(&sh.kind) && !lies_flat(sh)) else { return 0.0 };
            let d = *tip - cpos(sh);
            if d.x + d.y < -1.0 { height(sh) } else { 0.0 }
        };
        let lifts = [lift(&cn.from, route.first()), lift(&cn.to, route.last())];
        ends.push((cn2, flat, drawing.is_none(), lifts));
    }

    // what stands up off the floor, as boxes in the picture: labels keep clear of them
    let boxes: Vec<Rect> = shown.iter().filter(|s| !library::is_container(&s.kind) && !lies_flat(s) || icon_like(s)).map(|s| standing_box(s, c)).collect();

    // the blocks, back to front
    let mut standing: Vec<&Shape> = shown.iter().copied().filter(|s| !library::is_container(&s.kind)).collect();
    standing.sort_by(|a, b| depth_of(a).total_cmp(&depth_of(b)));
    for s in standing {
        if icon_like(s) {
            // the icon stands on a tile, its name below the tile's front corner
            let h = height(s);
            let t = tile_rect(s);
            let tile = Shape { kind: "rect".into(), x: t.min.x, y: t.min.y, w: t.width(), h: t.height(), rot: 0.0, text: String::new(),
                style: Style { fill: Some(s.style.fill.filter(|f| f.0[3] > 0).unwrap_or(Col([255, 252, 247, 255]))), opacity: s.style.opacity, depth: Some(h), ..Style::default() }, ..s.clone() };
            block(&cx, &mut out, &tile, c, svg);
            // standing on the middle of the tile
            // smaller than the tile, its foot just in front of the middle, so it reads as an
            // object standing on the tile rather than a picture pinned behind it
            let k = 0.64;
            let at = proj(c, cpos(s), h) - vec2(0.0, s.h * k * 0.36);
            let mut icon = s.clone();
            icon.rot = 0.0;
            // a see-through icon gets a paper backing, so the tile's edges don't run through it
            // (and is drawn in a bolder line, to hold up at video sizes)
            if icon.style.fill.map_or(true, |f| f.0[3] == 0) { icon.style.fill = Some(Col([255, 253, 249, 255])); }
            icon.style.width = Some(icon.style.width.unwrap_or(1.5).max(2.0) / k);
            render::draw_shape(&Ctx { view: upright(&v, &icon, at, k), ..cx }, &mut out, &icon, false);
            if !s.text.is_empty() {
                // the name goes where no connector arrives: under the front corner if that's
                // free, else beside the left or right corner, else over the icon
                let probe = upright(&v, &icon, Pos2::ZERO, 1.0);
                let tr = render::text_shapes(&Ctx { view: probe, ..cx }, &icon).iter()
                    .filter_map(|t| if let EShape::Text(ts) = t { Some(ts.galley.rect.translate(ts.pos.to_vec2())) } else { None })
                    .fold(Rect::NOTHING, |a, b| a.union(b));
                if tr.is_positive() {
                    // the text's middle relative to where `probe` put the shape, in picture units
                    let off = (tr.center() - probe.s(cpos(&icon))) / z;
                    let size = tr.size() / z + vec2(16.0, 8.0);
                    let bb = geom::bbox(&tile);
                    let front = proj(c, bb.max, 0.0);
                    let left = proj(c, pos2(bb.min.x, bb.max.y), 0.0) + vec2(0.0, h * 0.5);
                    let right = proj(c, pos2(bb.max.x, bb.min.y), 0.0) + vec2(0.0, h * 0.5);
                    let top = standing_box(s, c).min.y;
                    let spots = [
                        (front + vec2(0.0, 8.0 + size.y / 2.0), 6.0),
                        (left - vec2(size.x / 2.0 + 6.0, 0.0), 0.0),
                        (right + vec2(size.x / 2.0 + 6.0, 0.0), 0.0),
                        (pos2(proj(c, cpos(s), h).x, top - 6.0 - size.y / 2.0), -4.0),
                    ];
                    let clear = |q: Pos2| {
                        let r = Rect::from_center_size(q, size);
                        let near = lines.iter().map(|l| rect_dist(r, l)).fold(f32::MAX, f32::min);
                        let hit = boxes.iter().any(|b| b.shrink(2.0).intersects(r)) as i32 as f32;
                        near.min(40.0) - hit * 30.0
                    };
                    let q = spots.iter().map(|(q, bias)| (*q, clear(*q) + bias)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0).unwrap_or(spots[0].0);
                    let uv = upright(&v, &icon, q - off, 1.0);
                    out.extend(pill(&Ctx { view: uv, ..cx }, &icon, page_bg));
                }
            }
            continue;
        }
        if lies_flat(s) {
            // text and lines on the floor; a text's words stay upright
            if library::is_textlike(&s.kind) || s.kind == "image" {
                let at = if let Some(at) = places.get(&s.id) { *at } else { proj(c, cpos(s), 0.0) };
                let uv = upright(&v, s, at, 1.0);
                render::draw_shape(&Ctx { view: uv, ..cx }, &mut out, s, true);
            } else {
                for part in library::shape_parts(s) {
                    let pts: Vec<Pos2> = part.pts.iter().map(|q| p(l2w(s, *q), 0.0)).collect();
                    line(&mut out, pts, part.closed, Stroke::new(s.style.width.unwrap_or(1.5) * z, render::stroke_of(&s.style, pal.shape_stroke)));
                }
                out.extend(render::text_shapes(&Ctx { view: upright(&v, s, proj(c, cpos(s), 0.0), 1.0), ..cx }, s));
            }
            continue;
        }
        block(&cx, &mut out, s, c, svg);
        let h = height(s);
        {
            // words upright in the middle of the top
            let uv = upright(&v, s, proj(c, cpos(s), h), 1.0);
            out.extend(render::text_shapes(&Ctx { view: uv, ..cx }, s));
        }
    }

    // arrowheads (with the last bit of line into them) and labels, over the blocks
    for (cn, flat, labelled, [lift_start, lift_end]) in ends {
        let tail = |pts: &[Pos2]| -> Vec<Pos2> {
            let len = geom::poly_len(pts);
            if len <= 0.0 { return pts.to_vec(); }
            let rev: Vec<Pos2> = pts.iter().rev().copied().collect();
            let mut t = crate::anim::cut(&rev, (18.0 / len).min(1.0));
            t.reverse();
            t
        };
        let lifted = |mut t: Vec<Pos2>, h: f32| { if let Some(l) = t.last_mut() { *l -= vec2(0.0, h); } t };
        if cn.arrow_end != Arrow::None || lift_end > 0.0 {
            let mut c2 = cn.clone();
            c2.arrow_start = Arrow::None;
            render::draw_conn(&cx, &mut out, &c2, lifted(tail(&flat), lift_end), page_bg, false);
        }
        if cn.arrow_start != Arrow::None || lift_start > 0.0 {
            let mut c2 = cn.clone();
            (c2.arrow_end, c2.arrow_start) = (cn.arrow_start, Arrow::None);
            let rev: Vec<Pos2> = flat.iter().rev().copied().collect();
            render::draw_conn(&cx, &mut out, &c2, lifted(tail(&rev), lift_start), page_bg, false);
        }
        if labelled { out.extend(render::conn_label(&cx, &cn, &clear_run(&flat, &boxes), page_bg)); }
    }

    for (q, col, w) in dots {
        let r = (w * 1.6 + 4.0) * z;
        out.push(EShape::circle_filled(q, r * 2.2, col.gamma_multiply(0.18)));
        out.push(EShape::circle_filled(q, r * 1.45, col.gamma_multiply(0.35)));
        out.push(EShape::circle_filled(q, r, col));
        out.push(EShape::circle_filled(q, r * 0.45, Color32::from_white_alpha(230)));
    }
    out
}

/// A name in a rounded pill with an ink edge.
fn pill(cx: &Ctx, s: &Shape, bg: Color32) -> Vec<EShape> {
    let text = render::text_shapes(cx, s);
    let z = cx.view.zoom;
    let o = s.style.opacity.unwrap_or(1.0);
    let mut out = vec![];
    for t in &text {
        if let EShape::Text(ts) = t {
            let r = ts.galley.rect.translate(ts.pos.to_vec2()).expand2(vec2(7.0, 3.0) * z);
            let pts = rounded(r, r.height() / 2.0);
            out.push(EShape::Path(PathShape { points: pts, closed: true, fill: render::with_alpha(bg, o), stroke: PathStroke::new(1.3 * z, render::with_alpha(cx.pal.shape_stroke, o)) }));
        }
    }
    out.extend(text);
    out
}

/// The outline of a rectangle with round corners (as points, so exports draw it the same).
fn rounded(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut pts = vec![];
    let corners = [(r.right_bottom() - vec2(rad, rad), 0.0), (r.left_bottom() + vec2(rad, -rad), 90.0), (r.left_top() + vec2(rad, rad), 180.0), (r.right_top() + vec2(-rad, rad), 270.0)];
    for (c, a0) in corners {
        for k in 0..=6 {
            let a = (a0 + k as f32 * 15.0f32).to_radians();
            pts.push(c + vec2(a.cos(), a.sin()) * rad);
        }
    }
    pts
}

/// One shape as a block: the sides that face us, then the top with everything drawn on it.
fn block(cx: &Ctx, out: &mut Vec<EShape>, s: &Shape, c: Pos2, svg: bool) {
    let v = cx.view;
    let z = v.zoom;
    let p = |q: Pos2, h: f32| v.s(proj(c, q, h));
    let h = height(s);
    let parts = library::shape_parts(s);
    let Some(main) = parts.iter().find(|q| q.kind == PK::Main && q.closed) else { return };
    // plain boxes (and icon tiles) get softly rounded corners
    let base: Vec<Pos2> = if s.kind == "rect" && s.rot == 0.0 {
        let r = Rect::from_min_size(pos2(s.x, s.y), vec2(s.w, s.h));
        round_rect(r, tile_radius(r))
    } else { main.pts.iter().map(|q| l2w(s, *q)).collect() };
    if base.len() < 3 { return; }
    let top_fill = render::fill_of(s, cx.pal);
    let ink = render::stroke_of(&s.style, cx.pal.shape_stroke);
    let sw = s.style.width.unwrap_or(1.5).max(1.8) * z;
    let st = Stroke::new(sw, ink);

    // which way round the outline goes, so each edge knows its outside
    let area: f32 = base.iter().zip(base.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum();
    let n = base.len();
    let outward = |i: usize| {
        let d = base[(i + 1) % n] - base[i];
        let nn = if area > 0.0 { vec2(d.y, -d.x) } else { vec2(-d.y, d.x) };
        if nn.length() > 1e-5 { nn.normalized() } else { Vec2::ZERO }
    };
    // an edge faces us when its outside points down the page (toward +x+y)
    let faces = |i: usize| { let o = outward(i); o.x + o.y > 0.02 };

    if h > 0.0 {
        for i in 0..n {
            if !faces(i) { continue; }
            let (a, b) = (base[i], base[(i + 1) % n]);
            let o = outward(i);
            // light from the back left: faces turned right are darker
            let k = 0.82 - 0.085 * (o.x - o.y) / std::f32::consts::SQRT_2;
            let quad = [p(a, 0.0), p(b, 0.0), p(b, h), p(a, h)];
            // lighter just under the top edge, deeper toward the floor
            if svg {
                // bands straight down the face (the face is a slanted strip)
                let n = 4;
                for j in 0..n {
                    let (t0, t1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
                    let at = |t: f32| [quad[3] + (quad[0] - quad[3]) * t, quad[2] + (quad[1] - quad[2]) * t];
                    let ([a0, b0], [a1, b1]) = (at((t0 - 0.06).max(0.0)), at((t1 + 0.06).min(1.0)));
                    fill(out, &[a0, b0, b1, a1], shade(top_fill, k * (1.0 - 0.09 * (t0 + t1) / 2.0)), true);
                }
            } else {
                let mut m = Mesh::default();
                let (hi, lo) = (shade(top_fill, k), shade(top_fill, k * 0.91));
                for (q, col) in quad.iter().zip([lo, lo, hi, hi]) { m.colored_vertex(*q, col); }
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                out.push(EShape::mesh(m));
            }
        }
        // the outline of the sides: the bottom edges we see, and the corners
        let mut run: Vec<Pos2> = vec![];
        for i in 0..n {
            if faces(i) {
                if run.is_empty() { run.push(p(base[i], 0.0)); }
                run.push(p(base[(i + 1) % n], 0.0));
            } else if !run.is_empty() { line(out, std::mem::take(&mut run), false, st); }
        }
        if !run.is_empty() { line(out, run, false, st); }
        for i in 0..n {
            let prev = (i + n - 1) % n;
            let (fa, fb) = (faces(prev), faces(i));
            if !fa && !fb { continue; }
            let turn = outward(prev).dot(outward(i));
            if fa != fb || turn < 0.9 { out.push(EShape::line_segment([p(base[i], 0.0), p(base[i], h)], st)); }
        }
    }

    // the top: the shape's own drawing, laid on it
    let top: Vec<Pos2> = base.iter().map(|q| p(*q, h)).collect();
    // a touch of light at the back of the top, fading to the front
    fill_grad(out, &top, mix(top_fill, Color32::WHITE, 0.35), shade(top_fill, 0.97), svg);
    for part in parts.iter() {
        let pts: Vec<Pos2> = part.pts.iter().map(|q| p(l2w(s, *q), h)).collect();
        match part.kind {
            PK::Main if part.closed => {}
            PK::Main | PK::Line => line(out, pts, part.closed, Stroke::new(s.style.width.unwrap_or(1.5) * z, ink)),
            PK::Glyph => fill(out, &pts, ink, svg),
            PK::Tint => fill(out, &pts, render::with_alpha(ink, 0.16), svg),
            PK::Fill => fill(out, &pts, top_fill, svg),
            PK::Hit => {}
        }
    }
    line(out, top, true, st);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_tilts_about_its_middle() {
        let c = pos2(100.0, 100.0);
        assert_eq!(proj(c, c, 0.0), c);
        // along x the picture goes right and down, along y left and down, and up with height
        let px = proj(c, pos2(110.0, 100.0), 0.0);
        assert!(px.x > c.x && px.y > c.y);
        let py = proj(c, pos2(100.0, 110.0), 0.0);
        assert!(py.x < c.x && py.y > c.y);
        assert!((proj(c, c, 12.0).y - (c.y - 12.0)).abs() < 1e-4);
    }

    #[test]
    fn paper_comes_and_goes_with_the_look() {
        let mut p = Page::default();
        set(&mut p, true);
        assert!(p.iso && p.bg == Some(PAPER));
        set(&mut p, false);
        assert!(!p.iso && p.bg.is_none());
        p.bg = Some(Col([1, 2, 3, 255]));
        set(&mut p, true);
        set(&mut p, false);
        assert_eq!(p.bg, Some(Col([1, 2, 3, 255])));
    }

    #[test]
    fn blocks_have_sides_and_a_top() {
        let page = Page { shapes: vec![Shape { id: 1, kind: "rect".into(), x: 0.0, y: 0.0, w: 120.0, h: 60.0, ..Default::default() }], ..Default::default() };
        assert!(height(&page.shapes[0]) >= 10.0);
        let b = bounds(&page, 0.0);
        assert!(b.width() > 120.0 && b.height() > 40.0);
    }
}

#[cfg(test)]
mod dump {
    /// `NAQSHA_DUMP=dir cargo test dump_templates -- --ignored` writes every template as .nqs (to try looks on).
    #[test]
    #[ignore]
    fn dump_templates() {
        let dir = std::env::var("NAQSHA_DUMP").unwrap();
        for e in crate::templates::builtin() {
            std::fs::write(format!("{dir}/{}.nqs", e.id), serde_json::to_string(&e.doc).unwrap()).unwrap();
        }
    }
}
