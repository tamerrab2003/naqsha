//! Moving diagrams. Every animation is a loop: its state at time `t` comes from `phase(t)`, a
//! number from 0 to 1 that wraps once per period (2 s at normal speed). The editor draws the
//! state at the current time, the GIF export bakes frames over one loop, and the SVG export
//! writes the same motion as CSS keyframes.
use crate::model::*;
use egui::Pos2;

/// Speeds offered in the format pane.
pub const SPEEDS: [(f32, &str); 3] = [(0.5, "Slow"), (1.0, "Normal"), (2.0, "Fast")];

pub fn speed(st: &Style) -> f32 { st.anim_speed.unwrap_or(1.0).clamp(0.25, 4.0) }
/// Seconds per loop of this style's animation.
pub fn period(st: &Style) -> f32 { 2.0 / speed(st) }
/// Where in its loop the animation is at time `t` (0..1).
pub fn phase(st: &Style, t: f64) -> f32 { ((t / period(st) as f64).rem_euclid(1.0)) as f32 }

pub fn name(a: Anim) -> &'static str {
    match a { Anim::None => "None", Anim::Flow => "Flow", Anim::Dots => "Moving dots", Anim::Glow => "Glow", Anim::Pulse => "Pulse", Anim::Blink => "Blink", Anim::Spin => "Spin", Anim::Shake => "Shake" }
}
pub const FOR_SHAPES: [Anim; 6] = [Anim::None, Anim::Glow, Anim::Pulse, Anim::Blink, Anim::Spin, Anim::Shake];
pub const FOR_CONNS: [Anim; 5] = [Anim::None, Anim::Flow, Anim::Dots, Anim::Glow, Anim::Blink];

pub fn page_moves(p: &Page) -> bool {
    p.shapes.iter().any(|s| s.style.anim != Anim::None) || p.conns.iter().any(|c| c.style.anim != Anim::None)
}

/// Length of one loop of everything on the page (the slowest period; the others divide it).
pub fn loop_secs(p: &Page) -> f32 {
    let shapes = p.shapes.iter().filter(|s| s.style.anim != Anim::None).map(|s| period(&s.style));
    let conns = p.conns.iter().filter(|c| c.style.anim != Anim::None).map(conn_period);
    shapes.chain(conns).fold(0.0, f32::max).max(0.5)
}

/// Seconds per loop of a connector's animation: its items take turns, so a loop lasts until the
/// first comes round again.
pub fn conn_period(c: &Conn) -> f32 { period(&c.style) * if c.style.anim == Anim::Dots { c.carry.len().max(1) as f32 } else { 1.0 } }

/// How big a connector's moving things are along the line: its biggest item, or a dot.
fn item_size(c: &Conn) -> f32 {
    if c.carry.is_empty() { 2.0 * dot_spacing(c.style.width.unwrap_or(1.5)).1 } else { c.carry.iter().map(|s| s.w.max(s.h)).fold(0.0, f32::max) }
}

/// The empty space between two moving dots or items when it isn't set.
pub fn default_gap(c: &Conn) -> f32 {
    if c.carry.is_empty() { dot_spacing(c.style.width.unwrap_or(1.5)).0 - item_size(c) } else { 22.0 }
}

/// Distance from one moving dot or item to the next along a line `total` long: a set number on
/// the line, or a set gap, or the usual gap.
pub fn conn_spacing(c: &Conn, total: f32) -> f32 {
    let size = item_size(c);
    let sp = match (c.carry_count, c.carry_gap) {
        (Some(n), _) if n > 0 => total / n as f32,
        (_, Some(g)) => size + g.max(0.0),
        _ => (size + default_gap(c)).max(dot_spacing(c.style.width.unwrap_or(1.5)).0),
    };
    sp.max(4.0)
}

/// How far a connector's moving dots or items have moved at time `t`. Items: one spacing per
/// period and a whole round of items per loop, so each keeps its place as the loop restarts.
/// Dots: two spacings per loop, as they always have.
pub fn carry_travel(c: &Conn, total: f32, t: f64) -> f32 {
    let n = if c.carry.is_empty() { 2.0 } else { c.carry.len() as f32 };
    conn_spacing(c, total) * n * ((t / conn_period(c) as f64).rem_euclid(1.0)) as f32
}

/// Where the carried items are along a polyline: (which item, centre, how far it has faded in,
/// 0..1). Items come out of the start one after another in list order and fade near the ends.
pub fn carried(pts: &[Pos2], spacing: f32, n: usize, offset: f32) -> Vec<(usize, Pos2, f32)> {
    let mut out = vec![];
    let sp = spacing as f64;
    if n == 0 || pts.len() < 2 || !(sp > 0.0) || !sp.is_finite() { return out; }
    let total = length(pts) as f64;
    let base = (offset as f64 / sp).floor() as i64;
    let mut next = (offset as f64).rem_euclid(sp);
    let mut j = 0i64;
    let mut s0 = 0.0f64;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x as f64 - a.x as f64, b.y as f64 - a.y as f64);
        let len = (dx * dx + dy * dy).sqrt();
        if !(len > 1e-4) { continue; }
        while next <= s0 + len {
            let f = (next - s0) / len;
            let fade = (next.min(total - next) / (sp * 0.5)).clamp(0.0, 1.0) as f32;
            let k = (-(j - base)).rem_euclid(n as i64) as usize;
            out.push((k, egui::pos2((a.x as f64 + dx * f) as f32, (a.y as f64 + dy * f) as f32), fade));
            next += sp;
            j += 1;
        }
        s0 += len;
    }
    out
}

/// 0..1..0 once per loop, smooth.
pub fn wave(ph: f32) -> f32 { 0.5 - 0.5 * (ph * std::f32::consts::TAU).cos() }

/// How strongly a glowing item glows (0.25..1).
pub fn glow_level(st: &Style, t: f64) -> f32 { 0.25 + 0.75 * wave(phase(st, t)) }

/// Is a blinking item in its dim half?
pub fn blink_off(st: &Style, t: f64) -> bool { phase(st, t) >= 0.5 }

/// The shape's geometry as drawn at time `t` (pulse, spin, shake and blink move or fade it).
pub fn shape_at(s: &Shape, t: f64) -> Option<Shape> {
    let ph = phase(&s.style, t);
    let mut a = s.clone();
    match s.style.anim {
        Anim::Pulse => {
            let k = 1.0 + 0.08 * wave(ph);
            let (cx, cy) = s.center();
            a.w = s.w * k; a.h = s.h * k;
            a.x = cx - a.w / 2.0; a.y = cy - a.h / 2.0;
        }
        Anim::Spin => a.rot = (s.rot + ph * 360.0).rem_euclid(360.0),
        Anim::Shake => a.x = s.x + 3.0 * (ph * std::f32::consts::TAU * 6.0).sin(),
        Anim::Blink if blink_off(&s.style, t) => a.style.opacity = Some(s.style.opacity.unwrap_or(1.0) * 0.18),
        _ => return None,
    }
    Some(a)
}

/// Flow dash pattern for a line of width `w` (dash, gap), in page units.
pub fn flow_dash(w: f32) -> (f32, f32) { (w * 3.0 + 9.0, w * 2.0 + 7.0) }
/// Distance between moving dots, and their radius.
pub fn dot_spacing(w: f32) -> (f32, f32) { (w * 6.0 + 18.0, w * 0.9 + 2.2) }
/// How far the pattern has moved along the line at this phase (patterns per loop: 3 for flow,
/// 2 for dots, so normal speed travels about 30 px a second).
pub fn travel(a: Anim, w: f32, ph: f32) -> f32 {
    match a {
        Anim::Flow => { let (d, g) = flow_dash(w); 3.0 * (d + g) * ph }
        Anim::Dots => 2.0 * dot_spacing(w).0 * ph,
        _ => 0.0,
    }
}

/// Pieces of a polyline covered by a dash pattern shifted `offset` along it (toward the end).
///
/// Worked in f64, from the pattern's own position: the canvas calls this with screen points,
/// which run to tens of thousands of pixels when zoomed in. In f32 there, a step of 1e-4 got
/// lost in the rounding and the loop stopped moving, which froze the app.
pub fn dashes(pts: &[Pos2], on: f32, off: f32, offset: f32) -> Vec<Vec<Pos2>> {
    let (on, per) = (on as f64, (on + off) as f64);
    let mut out = vec![];
    if pts.len() < 2 || !(per > 0.0) || !per.is_finite() { return out; }
    // where in the pattern the line starts: on while m < on
    let mut m = (-(offset as f64)).rem_euclid(per);
    let min_step = per * 1e-6;
    let mut cur: Vec<Pos2> = vec![];
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (ax, ay) = (a.x as f64, a.y as f64);
        let (dx, dy) = (b.x as f64 - ax, b.y as f64 - ay);
        let len = (dx * dx + dy * dy).sqrt();
        if !(len > 1e-4) { continue; }
        let at = |s: f64| egui::pos2((ax + dx * s / len) as f32, (ay + dy * s / len) as f32);
        let mut s = 0.0;
        while s < len {
            let on_now = m < on;
            let left = if on_now { on - m } else { per - m };
            let step = left.min(len - s).max(min_step);
            if on_now {
                if cur.is_empty() { cur.push(at(s)); }
                cur.push(at((s + step).min(len)));
            }
            s += step;
            m += step;
            if m >= per { m -= per; }
            // the pattern turned off before the corner: that dash ends here
            if on_now && m >= on && !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
        }
    }
    if cur.len() > 1 { out.push(cur); }
    out
}

pub fn length(pts: &[Pos2]) -> f32 { pts.windows(2).map(|w| (w[1] - w[0]).length()).sum() }

/// The first `f` (0..1) of a polyline, by length.
pub fn cut(pts: &[Pos2], f: f32) -> Vec<Pos2> {
    let mut left = length(pts) * f.clamp(0.0, 1.0);
    let mut out = vec![];
    for w in pts.windows(2) {
        if out.is_empty() { out.push(w[0]); }
        let len = (w[1] - w[0]).length();
        if len >= left { if len > 1e-6 { out.push(w[0] + (w[1] - w[0]) * (left / len)); } break; }
        out.push(w[1]);
        left -= len;
    }
    if out.len() < 2 { if let Some(p) = pts.first() { out = vec![*p, *p]; } }
    out
}

/// The point `f` (0..1) of the way along a polyline.
pub fn point_at(pts: &[Pos2], f: f32) -> Pos2 { cut(pts, f).last().copied().unwrap_or(Pos2::ZERO) }

/// Centres of the moving dots along a polyline (in f64, for the same reason as `dashes`).
pub fn dots(pts: &[Pos2], spacing: f32, offset: f32) -> Vec<Pos2> {
    let mut out = vec![];
    let sp = spacing as f64;
    if pts.len() < 2 || !(sp > 0.0) || !sp.is_finite() { return out; }
    let mut next = (offset as f64).rem_euclid(sp);
    let mut s0 = 0.0f64;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x as f64 - a.x as f64, b.y as f64 - a.y as f64);
        let len = (dx * dx + dy * dy).sqrt();
        if !(len > 1e-4) { continue; }
        while next <= s0 + len {
            let f = (next - s0) / len;
            out.push(egui::pos2((a.x as f64 + dx * f) as f32, (a.y as f64 + dy * f) as f32));
            next += sp;
        }
        s0 += len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn spacing_by_gap_or_by_number() {
        let mut c = Conn { style: Style { anim: Anim::Dots, ..Default::default() }, ..Default::default() };
        // plain dots: as they always were
        assert_eq!(conn_spacing(&c, 500.0), dot_spacing(1.5).0);
        c.carry_gap = Some(40.0);
        assert!((conn_spacing(&c, 500.0) - (40.0 + 2.0 * dot_spacing(1.5).1)).abs() < 1e-3);
        c.carry_count = Some(10);
        assert_eq!(conn_spacing(&c, 500.0), 50.0);
        // items: their size plus the gap
        c.carry_count = None;
        c.carry = vec![Shape { w: 30.0, h: 20.0, ..Default::default() }];
        assert_eq!(conn_spacing(&c, 500.0), 70.0);
        // a loop moves the items on by a whole round, so they come back to the same places
        assert!((carry_travel(&c, 500.0, conn_period(&c) as f64 * 0.999) - 70.0).abs() < 0.2);
    }

    #[test]
    fn carried_items_keep_their_order_as_they_move() {
        let line = [pos2(0.0, 0.0), pos2(1000.0, 0.0)];
        let names = |off: f32| carried(&line, 100.0, 3, off);
        let at = names(0.0);
        assert_eq!(at.len(), 11);
        // each item is followed by the next one in the list (it came out of the start later)
        for w in at.windows(2) { assert_eq!(w[0].0, (w[1].0 + 1) % 3); }
        // moving on by a bit keeps every item: the one at 300 is the same one at 340
        let later = names(40.0);
        let k = at.iter().find(|x| (x.1.x - 300.0).abs() < 0.1).unwrap().0;
        assert_eq!(later.iter().find(|x| (x.1.x - 340.0).abs() < 0.1).unwrap().0, k);
        // a whole round later they are all back in their places
        assert_eq!(names(300.0).iter().map(|x| x.0).collect::<Vec<_>>(), at.iter().map(|x| x.0).collect::<Vec<_>>());
        // they fade in at the start and out at the end
        assert_eq!(at[0].2, 0.0);
        assert_eq!(at[5].2, 1.0);
    }

    #[test]
    fn dashes_cover_the_pattern_and_move() {
        let line = [pos2(0.0, 0.0), pos2(100.0, 0.0)];
        let d = dashes(&line, 10.0, 10.0, 0.0);
        assert_eq!(d.len(), 5);
        assert!((d[0][0].x - 0.0).abs() < 1e-2 && (d[0].last().unwrap().x - 10.0).abs() < 1e-2);
        let d = dashes(&line, 10.0, 10.0, 5.0);
        assert!((d[0][0].x - 5.0).abs() < 1e-2 && (d[0].last().unwrap().x - 15.0).abs() < 1e-2, "{:?}", d[0]);
        // a dash turns the corner of a right-angle route as one piece
        let l = [pos2(0.0, 0.0), pos2(25.0, 0.0), pos2(25.0, 50.0)];
        let d = dashes(&l, 10.0, 10.0, 0.0);
        assert_eq!(d[1].len(), 3, "{:?}", d[1]);
    }

    #[test]
    fn far_out_lines_finish() {
        // a connector seen zoomed right in: screen points tens of thousands of pixels out
        let line = [pos2(-60_000.0, 37_000.0), pos2(60_000.0, 37_000.0), pos2(60_000.0, -90_000.0)];
        let t = std::time::Instant::now();
        let d = dashes(&line, 120.0, 90.0, 47.3);
        assert!(d.len() > 1000 && d.len() < 1300, "{}", d.len());
        assert!(dots(&line, 210.0, 33.0).len() > 1000);
        assert!(t.elapsed().as_millis() < 200);
        // and tiny patterns far out
        assert!(dashes(&[pos2(1.0e6, 0.0), pos2(1.0e6 + 50.0, 0.0)], 1e-3, 1e-3, 0.0).len() > 0);
    }

    #[test]
    fn cutting_a_line() {
        let l = [pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 30.0)];
        assert_eq!(cut(&l, 1.0).len(), 3);
        let half = cut(&l, 0.5);
        assert_eq!(half.len(), 3);
        assert!((half[2].y - 10.0).abs() < 1e-3);
        assert!((point_at(&l, 0.1).x - 4.0).abs() < 1e-3);
    }

    #[test]
    fn dots_and_loops() {
        let line = [pos2(0.0, 0.0), pos2(100.0, 0.0)];
        assert_eq!(dots(&line, 25.0, 0.0).len(), 5);
        assert!((dots(&line, 25.0, 10.0)[0].x - 10.0).abs() < 1e-3);
        let mut st = Style { anim: Anim::Glow, ..Default::default() };
        assert!((phase(&st, 0.5) - 0.25).abs() < 1e-5);
        st.anim_speed = Some(0.5);
        assert!((period(&st) - 4.0).abs() < 1e-5);
        let s = Shape { w: 100.0, h: 50.0, style: Style { anim: Anim::Pulse, ..Default::default() }, ..Default::default() };
        let big = shape_at(&s, 1.0).unwrap();
        assert!(big.w > 107.0 && (big.center().0 - 50.0).abs() < 1e-3);
    }
}
