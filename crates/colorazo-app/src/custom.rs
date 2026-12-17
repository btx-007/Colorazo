//! The special widgets of filter sections (`Control::Custom` in the control lists, BUILD_PLAN §9):
//! the Color Grading wheel, the HSL tiles and range scale, levels and curves, pickers and the menus whose
//! entries come from tables (films, tonings, grain profiles, border types).
//!
//! Like the generic controls they edit the filter's settings as JSON (`v`) and report hover previews in
//! `c.hover`.

use crate::i18n::tr;
use crate::panel::{clicked, num, swatch, Ctl, PanelState, Tool, YELLOW};
use crate::render::SampleKind;
use azo_core::presets::tonings::TONINGS;
use azo_core::presets::{COLOR_GRAIN_PROFILES, FILM_GRAIN_PROFILES};
use azo_ui::widgets::{curve_editor, hue_color, Edit, Slider};
use colorazo_core::presets::films;
use colorazo_core::settings::{color_grading, curves, film_look, hsl};
use colorazo_core::space::{enc3, hsv};
use colorazo_core::FilterKind;
use egui::{pos2, vec2, Color32, Mesh, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui};
use serde_json::{json, Map, Value};

/// Draws the custom widget `widget` for setting `key`.
pub fn show(
    ui: &mut Ui,
    st: &mut PanelState,
    c: &mut Ctl,
    key: &'static str,
    widget: &'static str,
    v: &mut Map<String, Value>,
) -> Edit {
    match widget {
        // The four ranges share one wheel, drawn at the first of them.
        "grade" if key == "global" => grading_wheel(ui, st, c, v),
        "grade" => Edit::default(),
        "hsl" if key == "global" => hsl_tiles(ui, st, c, v),
        "hsl" => Edit::default(),
        "levels" => levels(ui, c, v),
        "curves" => curves_widget(ui, c, v),
        "film" => film_menu(ui, c, v),
        "toning" => table_menu(
            ui,
            c,
            v,
            key,
            tr("panel.toning"),
            &TONINGS.iter().map(|t| (t.id, t.name)).collect::<Vec<_>>(),
        ),
        "grain_profile" => {
            let mut items = vec![(
                colorazo_core::settings::grain_profiles::ORIGINAL,
                "Original",
            )];
            items.extend(FILM_GRAIN_PROFILES.iter().map(|g| (g.id, g.name)));
            items.extend(COLOR_GRAIN_PROFILES.iter().map(|g| (g.id, g.name)));
            table_menu(ui, c, v, key, tr("panel.profile"), &items)
        }
        "border_type" => border_menu(ui, c, v, key),
        "seed" => {
            let mut e = Edit::default();
            if ui
                .button(tr("panel.vary"))
                .on_hover_text(tr("panel.vary_hint"))
                .clicked()
            {
                let seed = (num(v, key) as u32)
                    .wrapping_mul(747_796_405)
                    .wrapping_add(2_891_336_453);
                v.insert(key.into(), json!(seed >> 1));
                e = clicked();
                c.label = "Vary";
            }
            e
        }
        "variation" => variation(ui, c, v, key),
        "picker" | "skin_picker" => picker(ui, st, c, v, key),
        _ => {
            ui.label(RichText::new(format!("({key})")).weak());
            Edit::default()
        }
    }
}

// ---------------------------------------------------------------- menus from tables

/// A menu of `(id, name)` entries for a string setting, with hover previews.
fn table_menu(
    ui: &mut Ui,
    c: &mut Ctl,
    v: &mut Map<String, Value>,
    key: &'static str,
    label: &str,
    items: &[(&'static str, &'static str)],
) -> Edit {
    let mut e = Edit::default();
    let cur = v.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let shown = items
        .iter()
        .find(|(id, _)| *id == cur)
        .map_or(cur.clone(), |(_, n)| n.to_string());
    ui.horizontal(|ui| {
        ui.label(label);
        egui::ComboBox::from_id_salt((c.uid, key))
            .selected_text(shown)
            .width(170.0)
            .show_ui(ui, |ui| {
                for (id, name) in items {
                    let r = ui.selectable_label(cur == *id, *name);
                    if r.hovered() && cur != *id {
                        let mut h = v.clone();
                        h.insert(key.into(), json!(id));
                        c.hover = Some(h);
                    }
                    if r.clicked() && cur != *id {
                        v.insert(key.into(), json!(id));
                        e = clicked();
                        c.label = "Type";
                    }
                }
            });
    });
    e
}

/// The border types of the shared Image Borders (`type_1` … `type_15`).
const BORDER_IDS: [(&str, &str); 15] = [
    ("type_1", "Type 1"),
    ("type_2", "Type 2"),
    ("type_3", "Type 3"),
    ("type_4", "Type 4"),
    ("type_5", "Type 5"),
    ("type_6", "Type 6"),
    ("type_7", "Type 7"),
    ("type_8", "Type 8"),
    ("type_9", "Type 9"),
    ("type_10", "Type 10"),
    ("type_11", "Type 11"),
    ("type_12", "Type 12"),
    ("type_13", "Type 13"),
    ("type_14", "Type 14"),
    ("type_15", "Type 15"),
];

fn border_menu(ui: &mut Ui, c: &mut Ctl, v: &mut Map<String, Value>, key: &'static str) -> Edit {
    let mut items: Vec<(&'static str, &'static str)> = vec![(azo_core::settings::OFF, "Off")];
    items.extend(BORDER_IDS);
    table_menu(ui, c, v, key, tr("panel.border"), &items)
}

/// Film menu of a Film Look family: choosing a film loads its details (BUILD_PLAN §6.20).
fn film_menu(ui: &mut Ui, c: &mut Ctl, v: &mut Map<String, Value>) -> Edit {
    let table = match c.kind {
        FilterKind::FilmFaded => films::FADED,
        FilterKind::FilmModern => films::MODERN,
        FilterKind::FilmToy => films::TOY,
        _ => films::EARLY,
    };
    let mut e = Edit::default();
    let cur = v
        .get("film")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let load = |v: &Map<String, Value>, f: &films::Film| {
        let mut m = v.clone();
        m.insert("film".into(), json!(f.name));
        if let Value::Object(d) =
            serde_json::to_value(film_look::FilmDetails::of(f)).unwrap_or_default()
        {
            m.extend(d);
        }
        m
    };
    ui.horizontal(|ui| {
        ui.label(tr("panel.film"));
        egui::ComboBox::from_id_salt((c.uid, "film"))
            .selected_text(&cur)
            .width(190.0)
            .show_ui(ui, |ui| {
                for f in table {
                    let r = ui.selectable_label(cur == f.name, f.name);
                    if r.hovered() && cur != f.name {
                        c.hover = Some(load(v, f));
                    }
                    if r.clicked() {
                        *v = load(v, f);
                        e = clicked();
                        c.label = "Film";
                    }
                }
            });
    });
    e
}

/// Variation buttons 1–4 (Two-Color Filter, Style Toner).
fn variation(ui: &mut Ui, c: &mut Ctl, v: &mut Map<String, Value>, key: &'static str) -> Edit {
    let mut e = Edit::default();
    let cur = num(v, key) as u8;
    ui.horizontal(|ui| {
        ui.label(tr("panel.variation"));
        for n in 1..=4u8 {
            let r = ui.selectable_label(cur == n, n.to_string());
            if r.hovered() && cur != n {
                let mut h = v.clone();
                h.insert(key.into(), json!(n));
                c.hover = Some(h);
            }
            if r.clicked() && cur != n {
                v.insert(key.into(), json!(n));
                e = clicked();
                c.label = "Variation";
            }
        }
    });
    e
}

// ---------------------------------------------------------------- pickers

/// Pipette (BUILD_PLAN §9 "Pickers"): a swatch of the picked colour and a button that arms the pipette;
/// the next click on the image samples the output of the filters above this one.
fn picker(
    ui: &mut Ui,
    st: &mut PanelState,
    c: &mut Ctl,
    v: &mut Map<String, Value>,
    key: &'static str,
) -> Edit {
    let mut e = Edit::default();
    let kind = if key == "picked" && c.kind == FilterKind::WhiteBalance {
        SampleKind::LinearRgb
    } else {
        SampleKind::OklabAb
    };
    let tool = Tool::Picker {
        uid: c.uid,
        key,
        kind,
    };
    let active = st.tool == Some(tool);
    let value: Option<Vec<f32>> = v
        .get(key)
        .and_then(|x| serde_json::from_value(x.clone()).ok());
    ui.horizontal(|ui| {
        ui.label(tr("panel.picked"));
        match &value {
            Some(p) => {
                swatch(ui, picked_colour(p), 16.0);
            }
            None => {
                ui.label(RichText::new(tr("panel.nothing_picked")).weak().small());
            }
        }
        if ui
            .selectable_label(active, "💧")
            .on_hover_text(tr("panel.pipette_hint"))
            .clicked()
        {
            st.tool = if active { None } else { Some(tool) };
            st.selected = Some(c.uid);
        }
        let clearable = c.kind != FilterKind::Skin;
        if clearable && value.is_some() && ui.small_button(tr("panel.clear")).clicked() {
            v.insert(key.into(), Value::Null);
            e = clicked();
            c.label = "Picked";
        }
    });
    e
}

/// Display colour of a picked value: linear RGB (3 numbers) or Oklab a, b at mid lightness (2).
fn picked_colour(p: &[f32]) -> Color32 {
    let rgb = if p.len() == 3 {
        enc3([p[0], p[1], p[2]])
    } else {
        colorazo_core::space::fit(colorazo_core::space::from_oklab([0.65, p[0], p[1]]))
    };
    let b = rgb.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);
    Color32::from_rgb(b[0], b[1], b[2])
}

/// Index of the HSL channel whose centre is nearest to the HSV hue of an encoded colour.
pub fn hsl_channel_of(rgb: [f32; 3]) -> u8 {
    let h = hsv(rgb).0;
    let mut best = (0u8, f32::MAX);
    for (i, (_, c)) in hsl::CHANNELS.iter().enumerate() {
        let d = ((h - c).rem_euclid(360.0)).min((c - h).rem_euclid(360.0));
        if d < best.1 {
            best = (i as u8, d);
        }
    }
    best.0
}

// ---------------------------------------------------------------- Color Grading wheel

const RANGES: [&str; 4] = ["global", "shadows", "midtones", "highlights"];

/// The Color Grading wheel (BUILD_PLAN §6.8, guide p.285): tabs for Global, Shadows, Midtones and
/// Highlights (Ctrl+click selects several, which then move together), a hue/saturation wheel with
/// constraints (Shift: saturation only, Ctrl: hue only), the H/S/L numbers and the luminance slider.
fn grading_wheel(
    ui: &mut Ui,
    st: &mut PanelState,
    c: &mut Ctl,
    v: &mut Map<String, Value>,
) -> Edit {
    let mut e = Edit::default();
    let mut grades: [color_grading::Grade; 4] = RANGES.map(|k| {
        v.get(k)
            .and_then(|x| serde_json::from_value(x.clone()).ok())
            .unwrap_or_default()
    });
    let (sel, main) = st
        .grade_sel
        .entry(c.uid)
        .or_insert(([true, false, false, false], 0));

    // Tabs.
    ui.horizontal(|ui| {
        for (i, name) in ["Global", "Shadows", "Midtones", "Highlights"]
            .iter()
            .enumerate()
        {
            let r = ui
                .selectable_label(sel[i], *name)
                .on_hover_text(tr("panel.grade_tab_hint"));
            if r.clicked() {
                if ui.input(|i| i.modifiers.command) {
                    sel[i] = !sel[i] || !sel.iter().any(|s| *s);
                    if sel[i] {
                        *main = i;
                    } else if *main == i {
                        *main = sel.iter().position(|s| *s).unwrap_or(0);
                    }
                } else {
                    *sel = [false; 4];
                    sel[i] = true;
                    *main = i;
                }
            }
        }
    });

    // Wheel.
    let size = ui.available_width().min(220.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click_and_drag());
    let centre = rect.center();
    let radius = size / 2.0 - 8.0;
    paint_wheel(ui.painter(), centre, radius);
    let at = |g: &color_grading::Grade| {
        let a = g.hue.to_radians();
        centre + vec2(a.cos(), -a.sin()) * radius * g.saturation / 100.0
    };
    for (i, g) in grades.iter().enumerate() {
        let colour = if sel[i] {
            YELLOW
        } else {
            Color32::from_gray(230)
        };
        let r = if i == *main { 6.0 } else { 4.5 };
        ui.painter().circle(
            at(g),
            r,
            Color32::from_black_alpha(80),
            Stroke::new(2.0, colour),
        );
    }
    if resp.double_clicked() {
        for (i, g) in grades.iter_mut().enumerate() {
            if sel[i] {
                g.saturation = 0.0;
            }
        }
        e |= clicked();
    } else if let Some(p) = resp
        .interact_pointer_pos()
        .filter(|_| resp.dragged() || resp.clicked())
    {
        let d = p - centre;
        let mut hue = (-d.y).atan2(d.x).to_degrees().rem_euclid(360.0);
        let mut sat = (d.length() / radius * 100.0).clamp(0.0, 100.0);
        let m = grades[*main];
        let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
        if shift {
            hue = m.hue;
        }
        if ctrl {
            sat = m.saturation;
        }
        let (dh, ds) = (hue - m.hue, sat - m.saturation);
        for (i, g) in grades.iter_mut().enumerate() {
            if sel[i] {
                g.hue = (g.hue + dh).rem_euclid(360.0);
                g.saturation = (g.saturation + ds).clamp(0.0, 100.0);
            }
        }
        e.changed = true;
        e.dragging = resp.dragged();
        e.committed = resp.clicked();
    }
    if resp.drag_stopped() {
        e.committed = true;
    }
    resp.on_hover_text(tr("panel.wheel_hint"));

    // H/S/L numbers and luminance of the main range (the change applies to all selected).
    let m = grades[*main];
    let mut nh = m.hue;
    let mut ns = m.saturation;
    let mut nl = m.luminance;
    ui.horizontal(|ui| {
        for (label, x, max) in [("H", &mut nh, 360.0), ("S", &mut ns, 100.0)] {
            ui.label(label);
            let r = ui.add(egui::DragValue::new(x).range(0.0..=max).max_decimals(0));
            e.changed |= r.changed();
            e.committed |= r.drag_stopped() || (r.lost_focus() && r.changed());
        }
    });
    let r = Slider::pct("Luminance", color_grading::LUMINANCE_RANGE).show(ui, &mut nl);
    e |= r;
    let (dh, ds, dl) = (nh - m.hue, ns - m.saturation, nl - m.luminance);
    if dh != 0.0 || ds != 0.0 || dl != 0.0 {
        for (i, g) in grades.iter_mut().enumerate() {
            if sel[i] {
                g.hue = (g.hue + dh).rem_euclid(360.0);
                g.saturation = (g.saturation + ds).clamp(0.0, 100.0);
                g.luminance = (g.luminance + dl).clamp(-100.0, 100.0);
            }
        }
    }
    if e.changed || e.committed {
        for (k, g) in RANGES.iter().zip(grades) {
            v.insert((*k).into(), serde_json::to_value(g).unwrap_or_default());
        }
        c.label = "Color Wheel";
    }
    e
}

/// A hue/saturation disc: hue around, saturation outward (grey in the centre).
fn paint_wheel(p: &egui::Painter, centre: Pos2, radius: f32) {
    let mut mesh = Mesh::default();
    let segments = 72;
    let rings = 6;
    let grey = Color32::from_gray(128);
    for ring in 0..=rings {
        let t = ring as f32 / rings as f32;
        for s in 0..=segments {
            let h = s as f32 / segments as f32 * 360.0;
            let a = h.to_radians();
            let pos = centre + vec2(a.cos(), -a.sin()) * radius * t;
            let col = lerp_colour(grey, hue_color(h), t);
            mesh.colored_vertex(pos, col);
        }
    }
    let row = segments + 1;
    for ring in 0..rings {
        for s in 0..segments {
            let i = (ring * row + s) as u32;
            let j = i + row as u32;
            mesh.add_triangle(i, i + 1, j);
            mesh.add_triangle(i + 1, j + 1, j);
        }
    }
    p.add(Shape::mesh(mesh));
    p.circle_stroke(centre, radius, Stroke::new(1.0, Color32::from_gray(90)));
}

fn lerp_colour(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

// ---------------------------------------------------------------- HSL

/// HSL (BUILD_PLAN §6.35, pp. 304–310): a Global tile and eight colour tiles; the selected tile's sliders;
/// for a colour channel, its hue range scale with the chain button.
fn hsl_tiles(ui: &mut Ui, st: &mut PanelState, c: &mut Ctl, v: &mut Map<String, Value>) -> Edit {
    let mut e = Edit::default();
    let mut p: hsl::Params = serde_json::from_value(Value::Object(v.clone())).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        if ui
            .selectable_label(p.selected.is_none(), "Global")
            .clicked()
        {
            p.selected = None;
            e.changed = true;
        }
        for (i, (name, hue)) in hsl::CHANNELS.iter().enumerate() {
            let r = swatch(ui, hue_color(*hue), 20.0).on_hover_text(*name);
            if p.selected == Some(i as u8) {
                crate::tools::outline(ui.painter(), r.rect.expand(2.0), YELLOW);
            } else if !p.channels[i].is_neutral() {
                crate::tools::outline(ui.painter(), r.rect.expand(1.0), Color32::WHITE);
            }
            if r.clicked() {
                p.selected = Some(i as u8);
                e.changed = true;
            }
        }
        let tool = Tool::Picker {
            uid: c.uid,
            key: "selected",
            kind: SampleKind::LinearRgb,
        };
        let active = st.tool == Some(tool);
        if ui
            .selectable_label(active, "💧")
            .on_hover_text(tr("panel.hsl_pipette_hint"))
            .clicked()
        {
            st.tool = if active { None } else { Some(tool) };
            st.selected = Some(c.uid);
        }
    });
    use colorazo_core::settings::{HUE_ROTATE_RANGE, SIGNED_RANGE};
    match p.selected {
        None => {
            let g = &mut p.global;
            e |= Slider::pct("Hue", HUE_ROTATE_RANGE)
                .unit("°")
                .show(ui, &mut g.hue);
            e |= Slider::pct("Saturation", SIGNED_RANGE).show(ui, &mut g.saturation);
            e |= Slider::pct("Vibrancy", SIGNED_RANGE).show(ui, &mut g.vibrancy);
        }
        Some(i) => {
            let ch = &mut p.channels[i as usize];
            ui.label(RichText::new(hsl::CHANNELS[i as usize].0).strong());
            e |= Slider::pct("Hue", SIGNED_RANGE).show(ui, &mut ch.hue);
            e |= Slider::pct("Saturation", SIGNED_RANGE).show(ui, &mut ch.saturation);
            e |= Slider::pct("Luminance", SIGNED_RANGE).show(ui, &mut ch.luminance);
            e |= Slider::pct("Uniformity", SIGNED_RANGE).show(ui, &mut ch.uniformity);
            e |= hue_range(ui, c.uid, &mut ch.range, &mut p.chain);
            if ui.small_button(tr("panel.reset_range")).clicked() {
                ch.range = hsl::Channel::centred(hsl::CHANNELS[i as usize].1).range;
                e |= clicked();
            }
        }
    }
    e |= Slider::pct(
        "Picker Radius",
        colorazo_core::settings::PICKER_RADIUS_RANGE,
    )
    .unit(" px")
    .show(ui, &mut p.picker_radius);
    if e.changed || e.committed {
        if let Value::Object(m) = serde_json::to_value(p).unwrap_or_default() {
            *v = m;
        }
        c.label = "HSL";
    }
    e
}

/// The hue range scale (trapezoid `[a, b, c, d]` in degrees) with the chain button: chained, the handles
/// move in mirrored pairs. Adapted from Silverazo's colour-range editor.
fn hue_range(ui: &mut Ui, uid: u32, trap: &mut [f32; 4], chain: &mut bool) -> Edit {
    let mut e = Edit::default();
    let m = (trap[1] + trap[2]) / 2.0;
    let (lo, hi) = (m - 180.0, m + 180.0);
    let w = ui.available_width() - 30.0;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
        let strip = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 10.0), rect.max);
        let p = ui.painter_at(rect.expand(6.0));
        let steps = 48;
        for k in 0..steps {
            let t0 = k as f32 / steps as f32;
            let x0 = strip.left() + t0 * strip.width();
            let x1 = strip.left() + (k + 1) as f32 / steps as f32 * strip.width();
            let h = lo + (t0 + 0.5 / steps as f32) * (hi - lo);
            p.rect_filled(
                Rect::from_min_max(pos2(x0, strip.top()), pos2(x1 + 0.5, strip.bottom())),
                0.0,
                hue_color(h.rem_euclid(360.0)),
            );
        }
        let top = rect.top() + 6.0;
        let base = strip.top() - 2.0;
        let x = |h: f32| strip.left() + (h - lo) / (hi - lo) * strip.width();
        let pts = [
            pos2(x(trap[0]), base),
            pos2(x(trap[1]), top),
            pos2(x(trap[2]), top),
            pos2(x(trap[3]), base),
        ];
        p.add(Shape::convex_polygon(
            pts.to_vec(),
            Color32::from_white_alpha(40),
            Stroke::new(1.5, Color32::WHITE),
        ));
        for (k, pt) in pts.iter().enumerate() {
            let r = Rect::from_center_size(*pt, vec2(14.0, 14.0));
            let resp = ui.interact(r, ui.scope_id().with((uid, "trap", k)), Sense::drag());
            let hot = resp.hovered() || resp.dragged();
            p.circle(
                *pt,
                5.0,
                if hot { YELLOW } else { Color32::from_gray(220) },
                Stroke::new(1.0, Color32::BLACK),
            );
            if resp.dragged() {
                let dv = resp.drag_delta().x / strip.width() * (hi - lo);
                let old = trap[k];
                trap[k] += dv;
                if *chain {
                    trap[3 - k] -= trap[k] - old;
                }
                order_trap(trap, k);
                e.changed = true;
                e.dragging = true;
            }
            if resp.drag_stopped() {
                e.committed = true;
            }
        }
        let link = if *chain { "🔗" } else { "⛓" };
        if ui
            .selectable_label(*chain, link)
            .on_hover_text(tr("panel.chain"))
            .clicked()
        {
            *chain = !*chain;
            e |= clicked();
        }
    });
    e
}

/// Keeps a ≤ b ≤ c ≤ d after handle `k` moved (the moved handle pushes its neighbours).
fn order_trap(t: &mut [f32; 4], k: usize) {
    for j in k + 1..4 {
        t[j] = t[j].max(t[j - 1]);
    }
    for j in (0..k).rev() {
        t[j] = t[j].min(t[j + 1]);
    }
}

// ---------------------------------------------------------------- levels and curves

fn levels(ui: &mut Ui, c: &mut Ctl, v: &mut Map<String, Value>) -> Edit {
    let mut l: curves::Levels = v
        .get("levels")
        .and_then(|x| serde_json::from_value(x.clone()).ok())
        .unwrap_or_default();
    let mut e = Edit::default();
    ui.label(RichText::new(tr("panel.levels")).italics());
    e |= Slider::pct("Shadows", curves::LEVELS_SHADOWS_RANGE).show(ui, &mut l.shadows);
    e |= Slider::pct("Midtones", curves::LEVELS_MIDTONES_RANGE).show(ui, &mut l.midtones);
    e |= Slider::pct("Highlights", curves::LEVELS_HIGHLIGHTS_RANGE).show(ui, &mut l.highlights);
    if e.changed || e.committed {
        v.insert("levels".into(), serde_json::to_value(l).unwrap_or_default());
        c.label = "Levels";
    }
    e
}

fn curves_widget(ui: &mut Ui, c: &mut Ctl, v: &mut Map<String, Value>) -> Edit {
    let mut cv: curves::Curves = v
        .get("curves")
        .and_then(|x| serde_json::from_value(x.clone()).ok())
        .unwrap_or_default();
    let mut e = Edit::default();
    use curves::CurveChannel as Ch;
    ui.horizontal(|ui| {
        for (ch, name) in [
            (Ch::Rgb, "RGB"),
            (Ch::Red, "Red"),
            (Ch::Green, "Green"),
            (Ch::Blue, "Blue"),
        ] {
            if ui.selectable_label(cv.channel == ch, name).clicked() {
                cv.channel = ch;
                e.changed = true;
            }
        }
    });
    let (points, hist, colour) = match cv.channel {
        Ch::Rgb => (
            &mut cv.rgb,
            c.hist.map(|h| h.l.as_slice()),
            Color32::from_gray(200),
        ),
        Ch::Red => (
            &mut cv.red,
            c.hist.map(|h| h.r.as_slice()),
            Color32::from_rgb(230, 80, 80),
        ),
        Ch::Green => (
            &mut cv.green,
            c.hist.map(|h| h.g.as_slice()),
            Color32::from_rgb(80, 200, 90),
        ),
        Ch::Blue => (
            &mut cv.blue,
            c.hist.map(|h| h.b.as_slice()),
            Color32::from_rgb(90, 130, 240),
        ),
    };
    e |= curve_editor(ui, &format!("curve{}", c.uid), points, hist, colour);
    if e.changed || e.committed {
        v.insert(
            "curves".into(),
            serde_json::to_value(&cv).unwrap_or_default(),
        );
        c.label = "Curves";
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipette_picks_the_nearest_hsl_channel() {
        assert_eq!(hsl_channel_of([1.0, 0.0, 0.0]), 0);
        assert_eq!(hsl_channel_of([0.1, 0.2, 0.9]), 5);
        assert_eq!(hsl_channel_of([1.0, 0.0, 0.05]), 0);
        assert_eq!(hsl_channel_of([0.9, 0.85, 0.1]), 2);
    }

    #[test]
    fn border_list_matches_the_shared_table() {
        assert_eq!(
            BORDER_IDS.len(),
            azo_core::presets::borders::BORDER_TYPE_TABLE.len()
        );
        for (id, _) in BORDER_IDS {
            assert!(
                azo_core::presets::borders::border_type(id).is_some(),
                "{id}"
            );
        }
    }

    #[test]
    fn trapezoid_stays_ordered() {
        let mut t = [0.0, 10.0, 20.0, 30.0];
        t[1] = 35.0;
        order_trap(&mut t, 1);
        assert!(t.windows(2).all(|w| w[0] <= w[1]), "{t:?}");
    }
}
