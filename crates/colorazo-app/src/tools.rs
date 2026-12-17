//! On-image tools (BUILD_PLAN §9): "place centre" points (Center Light, the vignettes, Reflector's
//! source), Reflector's light direction, and the gradient line of the graduated and two-colour filters
//! with handles for position (shift), angle (rotation) and transition (blend). Drawn only for the selected
//! filter section. A pending pipette or point tool takes the next click on the image.
//!
//! The geometry matches the engine: points are fractions of width and height; the gradient is the line
//! of `colorazo_core::filters::shapes::Gradient`.

use crate::panel::{num, PanelState, Tool, YELLOW};
use azo_ui::widgets::Edit;
use colorazo_core::settings::controls::Control;
use colorazo_core::{FilterKind, Settings};
use egui::{vec2, Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use serde_json::{json, Map, Value};

/// Where the whole image is on screen.
#[derive(Clone, Copy, Debug)]
pub struct Geo {
    /// The whole image (it may extend past the visible pane).
    pub rect: Rect,
    /// Full-resolution size.
    pub w: f32,
    pub h: f32,
}

impl Geo {
    /// Screen position of full-resolution pixel `(x, y)`.
    pub fn screen(&self, x: f32, y: f32) -> Pos2 {
        self.rect.min
            + vec2(
                x / self.w * self.rect.width(),
                y / self.h * self.rect.height(),
            )
    }
    /// Full-resolution pixel under screen position `p`.
    pub fn image(&self, p: Pos2) -> (f32, f32) {
        let d = p - self.rect.min;
        (
            d.x / self.rect.width() * self.w,
            d.y / self.rect.height() * self.h,
        )
    }
}

/// What the tools did this frame.
#[derive(Default)]
pub struct ToolOut {
    pub edit: Edit,
    pub label: String,
    /// A pipette click: the tool and where (full-resolution pixels).
    pub sample: Option<(Tool, [f32; 2])>,
}

/// The gradient line in full-resolution pixels: centre, direction, normal, half transition width.
pub fn gradient_line(v: &Map<String, Value>, w: f32, h: f32) -> (Vec2, Vec2, Vec2, f32) {
    let r = num(v, "rotation").to_radians();
    let s = w.min(h);
    let c = vec2(0.5 * w, (0.5 + 0.5 * num(v, "shift") / 100.0) * h);
    let dir = vec2(r.cos(), r.sin());
    let n = vec2(-r.sin(), r.cos());
    let half = 0.5 * (0.02 + 0.98 * num(v, "blend") / 100.0) * s;
    (c, dir, n, half)
}

/// The shift that puts the gradient line through `p` (full-resolution pixels), −100..100.
pub fn shift_through(v: &Map<String, Value>, w: f32, h: f32, p: Vec2) -> f32 {
    let (c, _, n, _) = gradient_line(v, w, h);
    if n.y.abs() < 0.05 {
        return num(v, "shift");
    }
    let cy = p.y + (p.x - c.x) * n.x / n.y;
    ((cy / h - 0.5) * 200.0).clamp(-100.0, 100.0)
}

/// The blend (transition, %) whose half width is `half` pixels.
pub fn blend_for(half: f32, w: f32, h: f32) -> f32 {
    ((2.0 * half / w.min(h) - 0.02) / 0.98 * 100.0).clamp(0.0, 100.0)
}

fn has_gradient(kind: FilterKind) -> bool {
    let keys: Vec<&str> = kind.controls().iter().flat_map(|c| c.keys()).collect();
    ["blend", "shift", "rotation"]
        .iter()
        .all(|k| keys.contains(k))
}

fn points(kind: FilterKind) -> Vec<(&'static str, &'static str)> {
    kind.controls()
        .iter()
        .filter_map(|c| match c {
            Control::Point { key, label } => Some((*key, *label)),
            _ => None,
        })
        .collect()
}

/// A draggable round handle. Returns the drag response.
fn handle(ui: &mut Ui, id: egui::Id, at: Pos2, colour: Color32) -> egui::Response {
    let r = ui.interact(
        Rect::from_center_size(at, vec2(16.0, 16.0)),
        id,
        Sense::drag(),
    );
    let hot = r.hovered() || r.dragged();
    ui.painter().circle(
        at,
        if hot { 7.0 } else { 6.0 },
        if hot { YELLOW } else { colour },
        Stroke::new(1.5, Color32::BLACK),
    );
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    r
}

fn drag_edit(r: &egui::Response) -> Edit {
    Edit {
        changed: r.dragged(),
        committed: r.drag_stopped(),
        dragging: r.dragged(),
    }
}

/// Draws the tools of the selected filter over the image and handles their input. `click` is a click on
/// the image this frame (full-resolution pixels).
pub fn show(
    ui: &mut Ui,
    st: &mut PanelState,
    s: &mut Settings,
    geo: Geo,
    click: Option<Pos2>,
) -> ToolOut {
    let mut out = ToolOut::default();
    // A pending tool takes the click.
    if let Some(tool) = st.tool {
        if ui.rect_contains_pointer(geo.rect) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if let Some(p) = click {
            st.tool = None;
            match tool {
                Tool::Point { uid, key } => {
                    if let Some(f) = s.find_mut(uid) {
                        let kind = f.kind();
                        if let Value::Object(mut v) = f.params.to_value() {
                            v.insert(key.into(), json!([p.x / geo.w, p.y / geo.h]));
                            if let Ok(np) = kind.parse_params(Value::Object(v)) {
                                f.params = np;
                                out.edit = crate::panel::clicked();
                                out.label = format!("{}: {}", kind.info().name, key);
                            }
                        }
                    }
                }
                Tool::Picker { .. } => out.sample = Some((tool, [p.x, p.y])),
            }
            return out;
        }
    }
    let Some(uid) = st.selected else { return out };
    let Some(f) = s.find_mut(uid) else { return out };
    if !f.enabled {
        return out;
    }
    let kind = f.kind();
    let Value::Object(mut v) = f.params.to_value() else {
        return out;
    };
    let id = ui.scope_id().with(("tool", uid));
    let mut e = Edit::default();
    let mut label = "";
    let s_px = geo.w.min(geo.h);

    if has_gradient(kind) {
        let (c, dir, n, half) = gradient_line(&v, geo.w, geo.h);
        let clip = ui.clip_rect().intersect(geo.rect);
        let p = ui.painter().with_clip_rect(clip);
        let len = geo.w + geo.h;
        let line = |off: f32| {
            let a = c + n * off - dir * len;
            let b = c + n * off + dir * len;
            [geo.screen(a.x, a.y), geo.screen(b.x, b.y)]
        };
        p.line_segment(line(0.0), Stroke::new(2.0, Color32::WHITE));
        for off in [-half, half] {
            p.line_segment(line(off), Stroke::new(1.0, Color32::from_white_alpha(150)));
        }
        // Position.
        let mid = geo.screen(c.x, c.y);
        let r = handle(ui, id.with("shift"), mid, Color32::WHITE);
        if let Some(pp) = r.interact_pointer_pos().filter(|_| r.dragged()) {
            let (x, y) = geo.image(pp);
            v.insert(
                "shift".into(),
                json!(shift_through(&v, geo.w, geo.h, vec2(x, y))),
            );
            label = "Vertical Shift";
        }
        e |= drag_edit(&r);
        // Angle.
        let rot_at = c + dir * 0.3 * s_px;
        let r = handle(
            ui,
            id.with("rotation"),
            geo.screen(rot_at.x, rot_at.y),
            Color32::LIGHT_BLUE,
        );
        if let Some(pp) = r.interact_pointer_pos().filter(|_| r.dragged()) {
            let (x, y) = geo.image(pp);
            let a = (y - c.y).atan2(x - c.x).to_degrees();
            v.insert("rotation".into(), json!(a.clamp(-180.0, 180.0)));
            label = "Rotation";
        }
        e |= drag_edit(&r);
        // Transition.
        let t_at = c + n * half - dir * 0.15 * s_px;
        let r = handle(
            ui,
            id.with("blend"),
            geo.screen(t_at.x, t_at.y),
            Color32::from_gray(180),
        );
        if let Some(pp) = r.interact_pointer_pos().filter(|_| r.dragged()) {
            let (x, y) = geo.image(pp);
            let h = (vec2(x, y) - c).dot(n).abs();
            v.insert("blend".into(), json!(blend_for(h, geo.w, geo.h)));
            label = "Blend";
        }
        e |= drag_edit(&r);
    }

    for (key, l) in points(kind) {
        let pt = &v[key];
        let (fx, fy) = (
            pt[0].as_f64().unwrap_or(0.5) as f32,
            pt[1].as_f64().unwrap_or(0.5) as f32,
        );
        let at = geo.screen(fx * geo.w, fy * geo.h);
        ui.painter()
            .circle_stroke(at, 11.0, Stroke::new(1.5, Color32::from_black_alpha(160)));
        let r = handle(ui, id.with(key), at, Color32::WHITE);
        if let Some(pp) = r.interact_pointer_pos().filter(|_| r.dragged()) {
            let (x, y) = geo.image(pp);
            v.insert(
                key.into(),
                json!([(x / geo.w).clamp(0.0, 1.0), (y / geo.h).clamp(0.0, 1.0)]),
            );
            label = l;
        }
        e |= drag_edit(&r);
        // Reflector: the light direction from the source.
        if kind == FilterKind::Reflector && key == "source" {
            let a = num(&v, "angle").to_radians();
            let tip = vec2(fx * geo.w, fy * geo.h) + vec2(a.cos(), a.sin()) * 0.2 * s_px;
            let tip_s = geo.screen(tip.x, tip.y);
            ui.painter().arrow(at, tip_s - at, Stroke::new(2.0, YELLOW));
            let r = handle(ui, id.with("angle"), tip_s, YELLOW);
            if let Some(pp) = r.interact_pointer_pos().filter(|_| r.dragged()) {
                let (x, y) = geo.image(pp);
                let ang = (y - fy * geo.h)
                    .atan2(x - fx * geo.w)
                    .to_degrees()
                    .rem_euclid(360.0);
                v.insert("angle".into(), json!(ang));
                label = "Angle";
            }
            e |= drag_edit(&r);
        }
    }

    if e.changed || e.committed {
        if e.changed {
            if let Ok(np) = kind.parse_params(Value::Object(v)) {
                f.params = np;
                f.look = None;
            }
        }
        out.edit = e;
        out.label = format!("{}: {label}", kind.info().name);
    }
    out
}

/// A rectangle outline.
pub fn outline(p: &egui::Painter, r: Rect, c: Color32) {
    p.rect_stroke(r, 2.0, Stroke::new(2.0, c), egui::StrokeKind::Outside);
}

#[cfg(test)]
mod tests {
    use super::*;
    use colorazo_core::filters::shapes::Gradient;

    fn params(shift: f32, rotation: f32, blend: f32) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("shift".into(), json!(shift));
        m.insert("rotation".into(), json!(rotation));
        m.insert("blend".into(), json!(blend));
        m
    }

    /// The drawn line is where the engine's gradient is ½.
    #[test]
    fn line_matches_the_engine() {
        let (w, h) = (300.0, 200.0);
        for (shift, rot) in [(0.0, 0.0), (40.0, 0.0), (-30.0, 25.0), (10.0, -60.0)] {
            let v = params(shift, rot, 30.0);
            let (c, dir, _, _) = gradient_line(&v, w, h);
            let g = Gradient::new(
                &azo_core::filters::Canvas::whole(w as u32, h as u32),
                shift / 100.0,
                rot,
                0.3,
            );
            for t in [-60.0, 0.0, 50.0] {
                let p = c + dir * t;
                let val = g.at(p.x as usize, p.y as usize);
                assert!((val - 0.5).abs() < 0.05, "shift {shift} rot {rot}: {val}");
            }
        }
    }

    #[test]
    fn shift_handle_round_trips() {
        let (w, h) = (300.0, 200.0);
        let v = params(20.0, 15.0, 50.0);
        let (c, dir, _, _) = gradient_line(&v, w, h);
        let s = shift_through(&v, w, h, c + dir * 40.0);
        assert!((s - 20.0).abs() < 0.01, "{s}");
        let (_, _, _, half) = gradient_line(&v, w, h);
        assert!((blend_for(half, w, h) - 50.0).abs() < 0.01);
    }
}
