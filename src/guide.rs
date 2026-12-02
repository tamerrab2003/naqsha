//! The getting-started guide: a short tour of the basics, one page at a time, each with a small
//! live picture drawn by the same renderer as the canvas. It opens by itself the first time
//! Naqsha starts (then the template gallery follows) and any time from Help › Getting Started or
//! File › Guide.
use crate::app::{App, Modal};
use crate::i18n::{t, tr};
use crate::library;
use crate::model::*;
use egui::{vec2, Align, Color32, Id as EId, Key, Sense, Stroke};

/// One page of the tour: a title, a few short paragraphs, and the picture above them.
struct Stop {
    title: &'static str,
    body: &'static [&'static str],
    picture: fn() -> Page,
}

const STOPS: [Stop; 7] = [
    Stop {
        title: "Welcome to Naqsha",
        body: &[
            "Draw flowcharts, architecture, networks, data models and processes, and make them move.",
            "This short tour shows the basics. Open it again any time from Help › Getting Started, or File › Guide.",
        ],
        picture: welcome,
    },
    Stop {
        title: "Add shapes",
        body: &[
            "Drag a shape from the Shapes panel on the left onto the page, or type its name in the search box.",
            "Hover a shape and click one of its blue arrows to add a connected copy next to it (AutoConnect).",
            "Double-click a shape, or just start typing, to write in it.",
        ],
        picture: add_shapes,
    },
    Stop {
        title: "Connect them",
        body: &[
            "Hover a shape and drag from one of its × points to another shape, or pick the Connector tool (C).",
            "Drop an end anywhere along a shape's edge and it stays there. Lines between boxes keep straight as you move them.",
            "Drag the small handles on a line to reshape its route; Design › Tidy Lines straightens them all.",
        ],
        picture: connect,
    },
    Stop {
        title: "Make it look right",
        body: &[
            "The Format pane on the right changes colours, lines, text and arrows of whatever you select.",
            "Copy Style (⌥⌘C) and Paste Style (⌥⌘V) give other shapes the same look. Double-click Format Painter to paint several in a row.",
            "Design has themes for the whole diagram; ⇧⌘D switches between light and dark.",
        ],
        picture: style,
    },
    Stop {
        title: "Pages",
        body: &[
            "A diagram can have many pages: the tabs along the bottom, + for a new one, ☰ for the list of all of them.",
            "⌥⌘← and ⌥⌘→ move between pages. A shape can open a page of its own as a sub-diagram (⌘↓, and ⌘↑ to come back).",
        ],
        picture: pages,
    },
    Stop {
        title: "Bring it to life",
        body: &[
            "Select a line and pick an Effect under Animation: flowing dashes, moving dots, or shapes that travel along it, such as a message or a JSON tag.",
            "The Story tab turns a page into steps to present (View › Present) or to export as a video. View › Isometric stands the page up in 2.5D.",
        ],
        picture: alive,
    },
    Stop {
        title: "Save and share",
        body: &[
            "Save with ⌘S. Export to PNG, SVG, PDF, an animated GIF or Visio from the File tab.",
            "Open also reads draw.io and Visio files. Press ⌘/ to see every keyboard shortcut.",
        ],
        picture: share,
    },
];

/// Open the tour at its first page.
pub fn open(app: &mut App) {
    app.guide_step = 0;
    app.modal = Some(Modal::Guide);
}

/// The tour dialog. Returns false when it should close (it is then marked as seen).
pub fn dialog(app: &mut App, ctx: &egui::Context) -> bool {
    let pal = app.pal;
    let n = STOPS.len();
    let k = app.guide_step.min(n - 1);
    let stop = &STOPS[k];
    let mut open = true;
    let mut go: Option<usize> = None;
    let r = egui::Modal::new(EId::new("guide")).show(ctx, |ui| {
        ui.set_width(560.0);
        para(ui, &crate::i18n::trf("{n} of {all}", &[("n", &(k + 1).to_string()), ("all", &n.to_string())]), 11.0, pal.faint, false);
        para(ui, tr(stop.title), 19.0, pal.text, true);
        ui.add_space(8.0);
        // the picture, moving
        let (rect, _) = ui.allocate_exact_size(vec2(560.0, 200.0), Sense::hover());
        let paper = pal.page;
        ui.painter().rect(rect, 10.0, paper, Stroke::new(1.0, pal.border), egui::StrokeKind::Inside);
        let page = (stop.picture)();
        let doc = Document { pages: vec![page.clone()], ..Default::default() };
        crate::ui::page_picture(ui.painter(), &doc, &page, rect.shrink(16.0), &pal, app.now, 1.35);
        ui.add_space(10.0);
        // the same height on every page, so the buttons stay put
        ui.vertical(|ui| {
            ui.set_min_height(128.0);
            for p in stop.body {
                para(ui, &crate::platform::keys(tr(p)), 13.5, pal.text, false);
                ui.add_space(3.0);
            }
        });
        ui.add_space(12.0);
        ui.with_layout(crate::i18n::row_layout(Align::Center), |ui| {
            if k + 1 < n && ui.add(egui::Button::new(crate::i18n::rich(tr("Skip the tour"), 13.0, Some(pal.muted), false)).frame(false)).clicked() { open = false; }
            // where you are: a dot per page, click to jump
            ui.add_space(12.0);
            for i in 0..n {
                let (r, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                let c = if i == k { pal.accent } else { pal.border };
                ui.painter().circle_filled(r.center(), if i == k { 4.5 } else { 3.5 }, c);
                if resp.clicked() { go = Some(i); }
            }
            ui.with_layout(crate::i18n::end_layout(Align::Center), |ui| {
                let last = k + 1 == n;
                let next = egui::Button::new(crate::i18n::rich(tr(if last { "Start drawing" } else { "Next" }), 13.0, Some(Color32::WHITE), true)).fill(pal.accent).min_size(vec2(96.0, 30.0));
                if ui.add(next).clicked() { if last { open = false; } else { go = Some(k + 1); } }
                if k > 0 && ui.add(egui::Button::new(t("Previous")).min_size(vec2(72.0, 30.0))).clicked() { go = Some(k - 1); }
            });
        });
    });
    // arrow keys turn the pages (the right arrow on the last page finishes)
    let (right, left) = ctx.input(|i| (i.key_pressed(Key::ArrowRight), i.key_pressed(Key::ArrowLeft)));
    let (fwd, back) = if crate::i18n::rtl() { (left, right) } else { (right, left) };
    if fwd { if k + 1 < n { go = Some(k + 1); } else { open = false; } }
    if back && k > 0 { go = Some(k - 1); }
    if let Some(i) = go { app.guide_step = i; }
    if r.should_close() { open = false; }
    ctx.request_repaint_after(std::time::Duration::from_millis(33));
    if !open {
        app.set.guide_seen = true;
        // the first time, the template gallery comes next, as it would have without the tour
        if std::mem::take(&mut app.guide_then_gallery) && app.is_pristine() {
            app.gallery.cat = 0;
            app.gallery.search.clear();
            app.modal = Some(Modal::NewDiagram);
        }
    }
    open
}

/// A paragraph across the dialog, wrapped, and right-aligned in right-to-left languages.
fn para(ui: &mut egui::Ui, s: &str, size: f32, color: Color32, strong: bool) {
    let width = ui.available_width();
    let font = if strong { crate::render::font(size, true) } else { egui::FontId::proportional(size) };
    let rtl = crate::i18n::rtl() || crate::rtl::has_rtl(s);
    let g = if rtl {
        let fmt = egui::TextFormat { font_id: font, color, ..Default::default() };
        let p = ui.painter().clone();
        let j = crate::rtl::visual_job(s, fmt, width, Align::RIGHT, &mut |j| p.layout_job(j));
        p.layout_job(j)
    } else {
        ui.painter().layout(s.to_string(), font, color, width)
    };
    let (r, _) = ui.allocate_exact_size(vec2(width, g.rect.height()), Sense::hover());
    // a right-aligned galley's rows end at its origin
    let at = if rtl { egui::pos2(r.right() - g.rect.max.x, r.top()) } else { r.min };
    ui.painter().galley(at, g, color);
}

// ------------------------------------------------------------------ pictures

fn shape(id: Id, kind: &str, x: f32, y: f32, w: f32, h: f32, text: &str) -> Shape {
    Shape { id, kind: kind.into(), x, y, w, h, text: tr(text).into(), style: library::default_style(kind), ..Default::default() }
}

fn line(id: Id, a: Id, b: Id) -> Conn {
    Conn { id, from: End::Glued { shape: a, port: -1 }, to: End::Glued { shape: b, port: -1 }, ..Default::default() }
}

fn colours(s: &mut Shape, fill: &str, stroke: &str) {
    s.style.fill = Some(Col::hex(fill));
    s.style.stroke = Some(Col::hex(stroke));
}

fn page(shapes: Vec<Shape>, conns: Vec<Conn>) -> Page {
    Page { shapes, conns, line_jumps: false, ..Default::default() }
}

fn welcome() -> Page {
    let mut c1 = line(10, 1, 2);
    c1.style.anim = Anim::Flow;
    let mut c2 = line(11, 2, 3);
    c2.style.anim = Anim::Flow;
    page(vec![shape(1, "n_user", 0.0, 30.0, 56.0, 56.0, "You"), shape(2, "n_api", 170.0, 30.0, 56.0, 56.0, "API"), shape(3, "n_db", 340.0, 30.0, 56.0, 56.0, "Database")], vec![c1, c2])
}

fn add_shapes() -> Page {
    let a = shape(1, "rrect", 0.0, 20.0, 130.0, 64.0, "Receive order");
    let mut b = shape(2, "rrect", 230.0, 20.0, 130.0, 64.0, "Check stock");
    b.style.dash = Dash::Dashed;
    b.style.opacity = Some(0.55);
    let mut c = line(10, 1, 2);
    c.style.dash = Dash::Dashed;
    c.style.opacity = Some(0.55);
    page(vec![a, b], vec![c])
}

fn connect() -> Page {
    let mut c = line(10, 1, 2);
    c.text = tr("creates").into();
    let mut d = line(11, 1, 3);
    d.to = End::Glued { shape: 3, port: crate::geom::pin(0.0, 0.3) };
    page(vec![shape(1, "rect", 0.0, 0.0, 120.0, 64.0, "Sales order"), shape(2, "rect", 250.0, 0.0, 120.0, 64.0, "Invoice"), shape(3, "rect", 250.0, 110.0, 120.0, 64.0, "Shipment")], vec![c, d])
}

fn style() -> Page {
    let a = shape(1, "rrect", 0.0, 10.0, 110.0, 60.0, "Draft");
    let mut b = shape(2, "rrect", 150.0, 10.0, 110.0, 60.0, "Review");
    colours(&mut b, "#FEF3C7", "#D97706");
    b.style.bold = true;
    let mut c = shape(3, "ellipse", 300.0, 10.0, 110.0, 60.0, "Publish");
    colours(&mut c, "#D1FAE5", "#059669");
    c.style.shadow = true;
    let mut l1 = line(10, 1, 2);
    l1.style.dash = Dash::Dashed;
    let mut l2 = line(11, 2, 3);
    l2.style.stroke = Some(Col::hex("#059669"));
    l2.style.width = Some(2.5);
    page(vec![a, b, c], vec![l1, l2])
}

fn pages() -> Page {
    let mut v = vec![];
    for (i, name) in ["Overview", "Network", "Data"].into_iter().enumerate() {
        let k = i as f32;
        let mut s = shape(i as Id + 1, "rect", k * 34.0, k * 22.0, 190.0, 110.0, name);
        s.style.shadow = true;
        s.style.valign = Some(VAlign::Top);
        if i == 2 { colours(&mut s, "#EDE9FE", "#7C3AED"); }
        v.push(s);
    }
    let mut d = shape(9, "rect", 320.0, 40.0, 100.0, 56.0, "Detail");
    d.style.dash = Dash::Dashed;
    let mut c = line(10, 3, 9);
    c.style.dash = Dash::Dashed;
    v.push(d);
    page(v, vec![c])
}

fn alive() -> Page {
    let mut c = line(10, 1, 2);
    c.style.anim = Anim::Dots;
    let mut tag = crate::app::carry_item("rrect");
    tag.text = "JSON".into();
    colours(&mut tag, "#FEF3C7", "#D97706");
    c.carry = vec![crate::app::carry_item("n_email"), tag];
    let mut d = line(11, 2, 3);
    d.style.anim = Anim::Flow;
    page(vec![shape(1, "n_user", 0.0, 30.0, 56.0, 56.0, "Client"), shape(2, "n_server", 190.0, 30.0, 56.0, 56.0, "Server"), shape(3, "n_db", 370.0, 30.0, 56.0, 56.0, "Database")], vec![c, d])
}

fn share() -> Page {
    let mut v = vec![shape(1, "fc_document", 0.0, 50.0, 120.0, 76.0, "diagram.nqs")];
    let mut cs = vec![];
    for (i, name) in ["PNG", "SVG", "PDF", "GIF"].into_iter().enumerate() {
        let id = i as Id + 2;
        let mut s = shape(id, "rrect", 260.0, i as f32 * 44.0, 90.0, 34.0, name);
        colours(&mut s, "#EEF2FF", "#6366F1");
        v.push(s);
        let mut c = line(id + 10, 1, id);
        c.routing = Routing::Straight;
        cs.push(c);
    }
    page(v, cs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_something_in_it() {
        for s in &STOPS {
            let p = (s.picture)();
            assert!(!p.shapes.is_empty() && crate::geom::content_bounds(&p).is_some(), "{}", s.title);
            for c in &p.conns {
                for e in [c.from, c.to] { if let End::Glued { shape, .. } = e { assert!(p.shape(shape).is_some(), "{}: line to nowhere", s.title); } }
            }
        }
    }
}
