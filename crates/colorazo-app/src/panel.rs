//! The Filters stack of the right panel (BUILD_PLAN §9 "Filter section", p.270, p.272).
//!
//! Every filter section is drawn from the filter's control list (`colorazo_core::settings::controls`): the
//! values are edited through the setting's JSON keys and parsed back (and clamped) by the registry, so the
//! ranges live only in `colorazo-core`. Special widgets are in [`crate::custom`].
//!
//! The panel never renders: it edits the settings and reports what changed ([`PanelOut`]), including a
//! hover preview (a menu entry under the pointer, previewed until the pointer leaves).

use crate::custom;
use crate::i18n::tr;
use crate::render::{Histogram, SampleKind};
use azo_ui::widgets::{toggle_switch, Edit, Slider};
use colorazo_core::blend::BlendMode;
use colorazo_core::settings::controls::Control;
use colorazo_core::stack::FILTER_OPACITY_RANGE;
use colorazo_core::{FilterInstance, FilterKind, Settings, MAX_FILTERS};
use egui::{pos2, vec2, Color32, Rect, RichText, Sense, Stroke, Ui};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// The yellow of drop lines and selected handles.
pub const YELLOW: Color32 = Color32::from_rgb(240, 200, 40);

/// An on-image tool or pipette that is waiting for the user (one at a time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    /// The next click on the image sets point `key` of filter `uid`.
    Point { uid: u32, key: &'static str },
    /// The next click samples the colour for setting `key` of filter `uid`.
    Picker {
        uid: u32,
        key: &'static str,
        kind: SampleKind,
    },
}

/// Panel state that is not part of the settings.
#[derive(Default)]
pub struct PanelState {
    /// The section last clicked (its on-image tools are drawn).
    pub selected: Option<u32>,
    pub tool: Option<Tool>,
    pub add_search: String,
    /// Color Grading: which ranges the wheel edits (multi-select) and which is the main one.
    pub grade_sel: HashMap<u32, ([bool; 4], usize)>,
    /// Local adjustments: which filter's are focused, the armed tool, the overlay.
    pub local: crate::local::LocalUi,
    /// An image is open (the local adjustment tools need one).
    pub has_image: bool,
}

/// What the panel did this frame.
#[derive(Default)]
pub struct PanelOut {
    pub edit: Edit,
    /// History label of a committed change.
    pub label: String,
    /// Settings to preview while a menu entry is hovered.
    pub hover: Option<Settings>,
    /// "Import mask…" was chosen for this filter.
    pub import_mask: Option<u32>,
    /// The user asked for a missing AI model, or to cancel its download.
    pub ai_want: Option<crate::ai::Model>,
    pub ai_cancel: bool,
}

impl PanelOut {
    fn edit(&mut self, e: Edit, label: impl Into<String>) {
        if e.changed || e.committed {
            self.label = label.into();
        }
        self.edit |= e;
    }
}

/// A changed, committed edit (a click, a menu choice).
pub fn clicked() -> Edit {
    Edit {
        changed: true,
        committed: true,
        dragging: false,
    }
}

/// Moves the filter at `from` so it lands before the filter now at `slot` (`slot` = len: to the end).
/// Returns the new index, or `None` when nothing moves.
pub fn move_filter(s: &mut Settings, from: usize, slot: usize) -> Option<usize> {
    let n = s.stack.len();
    if from >= n || slot > n || slot == from || slot == from + 1 {
        return None;
    }
    let f = s.stack.remove(from);
    let to = if slot > from { slot - 1 } else { slot };
    s.stack.insert(to, f);
    Some(to)
}

/// The value of a number setting.
pub fn num(v: &Map<String, Value>, key: &str) -> f32 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32
}

/// The unit and precision of a slider, from its key and range.
fn slider_for<'a>(
    label: &'a str,
    key: &str,
    range: azo_core::settings::Range,
    hue: bool,
) -> Slider<'a> {
    let s = Slider::pct(label, range);
    if hue {
        return s.hue();
    }
    let span = range.max - range.min;
    if key.contains("rotation") || key.contains("angle") {
        s.unit("°")
    } else if span <= 5.0 {
        s.unit("").decimals(2, 0.01)
    } else if span < 100.0 || (range.min != 0.0 && range.min != -100.0) {
        s.unit("").decimals(1, 0.1)
    } else {
        s
    }
}

/// Context for drawing one filter's controls.
pub struct Ctl<'a> {
    pub uid: u32,
    pub kind: FilterKind,
    pub hist: Option<&'a Histogram>,
    /// A hover preview of this filter's settings (JSON), set by menus.
    pub hover: Option<Map<String, Value>>,
    /// The label of the last edited control.
    pub label: &'static str,
}

/// Draws `controls`, editing `v`.
pub fn draw_controls(
    ui: &mut Ui,
    st: &mut PanelState,
    c: &mut Ctl,
    controls: &[Control],
    v: &mut Map<String, Value>,
) -> Edit {
    let mut e = Edit::default();
    for (n, control) in controls.iter().enumerate() {
        let before = e;
        // Each control gets its own ID scope: two controls with the same label (or a custom widget's
        // inner sliders) must not share an egui ID.
        ui.push_id(n, |ui| match *control {
            Control::Slider {
                key,
                label,
                range,
                hue,
            } => {
                let mut x = num(v, key);
                let r = slider_for(label, key, range, hue).show(ui, &mut x);
                if r.changed {
                    v.insert(key.into(), Value::from(x));
                }
                e |= r;
                if r.changed || r.committed {
                    c.label = label;
                }
            }
            Control::Switch { key, label } => {
                let mut on = v.get(key).and_then(Value::as_bool).unwrap_or(false);
                ui.horizontal(|ui| {
                    if toggle_switch(ui, &mut on).clicked() {
                        v.insert(key.into(), Value::from(on));
                        e |= clicked();
                        c.label = label;
                    }
                    ui.label(label);
                });
            }
            Control::Choice {
                key,
                label,
                options,
            } => {
                let cur = v.get(key).and_then(Value::as_str).unwrap_or("").to_string();
                let shown = options
                    .iter()
                    .find(|(val, _)| *val == cur)
                    .map_or(cur.as_str(), |(_, l)| l);
                ui.horizontal(|ui| {
                    ui.label(label);
                    egui::ComboBox::from_id_salt((c.uid, key))
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            for (val, l) in options {
                                let r = ui.selectable_label(cur == *val, *l);
                                if r.hovered() {
                                    let mut h = v.clone();
                                    h.insert(key.into(), Value::from(*val));
                                    c.hover = Some(h);
                                }
                                if r.clicked() && cur != *val {
                                    v.insert(key.into(), Value::from(*val));
                                    e |= clicked();
                                    c.label = label;
                                }
                            }
                        });
                });
            }
            Control::Point { key, label } => {
                let p = v.get(key).cloned().unwrap_or_default();
                let (x, y) = (
                    p[0].as_f64().unwrap_or(0.5) as f32,
                    p[1].as_f64().unwrap_or(0.5) as f32,
                );
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.label(
                        RichText::new(format!("{:.0} %, {:.0} %", x * 100.0, y * 100.0))
                            .weak()
                            .small(),
                    );
                    let tool = Tool::Point { uid: c.uid, key };
                    let active = st.tool == Some(tool);
                    if ui
                        .selectable_label(active, tr("panel.place"))
                        .on_hover_text(tr("panel.place_hint"))
                        .clicked()
                    {
                        st.tool = if active { None } else { Some(tool) };
                        st.selected = Some(c.uid);
                    }
                });
            }
            Control::Advanced(inner) => {
                egui::CollapsingHeader::new(RichText::new(tr("panel.advanced")).italics())
                    .id_salt((c.uid, "advanced"))
                    .default_open(false)
                    .show(ui, |ui| e |= draw_controls(ui, st, c, inner, v));
            }
            Control::Custom { key, widget } => {
                e |= custom::show(ui, st, c, key, widget, v);
            }
        });
        if (e.changed || e.committed) && !(before.changed || before.committed) {
            st.selected = Some(c.uid);
        }
    }
    e
}

/// Hover preview of instance `i` with other fields (blend, look).
fn hover_with(base: &Settings, i: usize, f: impl FnOnce(&mut FilterInstance)) -> Settings {
    let mut s = base.clone();
    f(&mut s.stack[i]);
    s
}

/// The filter stack: one section per filter, the drop line while dragging, and "+ Add filter".
pub fn filters(
    ui: &mut Ui,
    st: &mut PanelState,
    s: &mut Settings,
    hist: Option<&Histogram>,
    out: &mut PanelOut,
) {
    let base = s.clone();
    let mut rects: Vec<Rect> = Vec::with_capacity(s.stack.len());
    let mut remove: Option<usize> = None;
    let dragging = egui::DragAndDrop::payload::<usize>(ui.ctx()).map(|p| *p);
    for i in 0..s.stack.len() {
        // One ID scope per filter: every section has an "Opacity" slider, many share labels.
        let uid = s.stack[i].uid;
        let rect = ui
            .push_id(uid, |ui| {
                section(ui, st, s, &base, i, hist, dragging, &mut remove, out)
            })
            .inner;
        rects.push(rect);
    }
    if let Some(i) = remove {
        let name = s.stack[i].kind().info().name;
        s.stack.remove(i);
        if st
            .selected
            .is_some_and(|u| !s.stack.iter().any(|f| f.uid == u))
        {
            st.selected = None;
            st.tool = None;
        }
        out.edit(clicked(), format!("{} {name}", tr("history.remove")));
    }

    // Reorder: a yellow line at the drop slot; releasing drops there (one history step).
    if let Some(from) = dragging {
        if let Some(p) = ui.ctx().pointer_interact_pos() {
            let slot = rects.iter().filter(|r| p.y > r.center().y).count();
            let y = match rects.get(slot) {
                Some(r) => r.top() - 3.0,
                None => rects.last().map_or(p.y, |r| r.bottom() + 1.0),
            };
            if let Some(first) = rects.first() {
                ui.painter().line_segment(
                    [pos2(first.left(), y), pos2(first.right(), y)],
                    Stroke::new(3.0, YELLOW),
                );
            }
            if ui.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(ui.ctx());
                let name = s.stack.get(from).map_or("", |f| f.kind().info().name);
                let dir = if slot > from {
                    tr("history.move_down")
                } else {
                    tr("history.move_up")
                };
                let label = format!("{dir} {name}");
                if move_filter(s, from, slot).is_some() {
                    out.edit(clicked(), label);
                }
            }
        }
    }

    ui.add_space(4.0);
    add_filter_menu(ui, st, s, &base, out);
}

/// One filter section. Returns its rectangle (for reordering).
#[allow(clippy::too_many_arguments)]
fn section(
    ui: &mut Ui,
    st: &mut PanelState,
    s: &mut Settings,
    base: &Settings,
    i: usize,
    hist: Option<&Histogram>,
    dragging: Option<usize>,
    remove: &mut Option<usize>,
    out: &mut PanelOut,
) -> Rect {
    let inst = &mut s.stack[i];
    let uid = inst.uid;
    let kind = inst.kind();
    let info = kind.info();
    let selected = st.selected == Some(uid);
    let mut frame = egui::Frame::group(ui.style()).inner_margin(6.0);
    if selected {
        frame = frame.stroke(Stroke::new(1.5, Color32::from_gray(150)));
    }
    if dragging == Some(i) {
        frame = frame.fill(ui.visuals().faint_bg_color);
    }
    let resp = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Header: handle · switch · name · reset · close.
        ui.horizontal(|ui| {
            let handle = ui
                .add(egui::Label::new(RichText::new("⠿").size(16.0)).sense(Sense::drag()))
                .on_hover_text(tr("panel.drag_hint"))
                .on_hover_cursor(egui::CursorIcon::Grab);
            if handle.drag_started() {
                handle.dnd_set_drag_payload(i);
            }
            if toggle_switch(ui, &mut inst.enabled).clicked() {
                let what = if inst.enabled {
                    tr("history.on")
                } else {
                    tr("history.off")
                };
                out.edit(clicked(), format!("{}: {what}", info.name));
            }
            let name = ui
                .add(
                    egui::Label::new(RichText::new(info.name).strong().size(14.5))
                        .sense(Sense::click_and_drag()),
                )
                .on_hover_text(tr("panel.name_hint"));
            if name.clicked() {
                inst.collapsed = !inst.collapsed;
                st.selected = Some(uid);
            }
            if name.drag_started() {
                name.dnd_set_drag_payload(i);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("✕")
                    .on_hover_text(tr("panel.remove"))
                    .clicked()
                {
                    *remove = Some(i);
                }
                if ui
                    .small_button("⟲")
                    .on_hover_text(tr("panel.reset_hint"))
                    .clicked()
                {
                    let keep = ui.input(|i| i.modifiers.alt);
                    inst.reset(keep);
                    out.edit(clicked(), format!("{}: {}", info.name, tr("history.reset")));
                }
            });
        });
        if inst.collapsed {
            return;
        }
        // Looks menu · blend menu · mix.
        ui.horizontal(|ui| {
            ui.menu_button("☰", |ui| {
                ui.set_min_width(180.0);
                for (n, look) in info.looks.iter().enumerate() {
                    let r = ui.selectable_label(inst.look == Some(n as u8), *look);
                    if r.hovered() {
                        if let Some(p) = kind.look(n) {
                            out.hover = Some(hover_with(base, i, |f| {
                                f.params = p;
                                f.look = Some(n as u8);
                            }));
                        }
                    }
                    if r.clicked() {
                        if let Some(p) = kind.look(n) {
                            inst.params = p;
                            inst.look = Some(n as u8);
                            out.edit(clicked(), format!("{}: {look}", info.name));
                        }
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text(tr("panel.looks"));
            if info.blend_allowed {
                egui::ComboBox::from_id_salt((uid, "blend"))
                    .selected_text(inst.blend.name())
                    .width(110.0)
                    .show_ui(ui, |ui| {
                        let mut group = None;
                        for m in BlendMode::ALL {
                            if group.is_some_and(|g| g != m.group()) {
                                ui.separator();
                            }
                            group = Some(m.group());
                            let r = ui.selectable_label(inst.blend == m, m.name());
                            if r.hovered() && inst.blend != m {
                                out.hover = Some(hover_with(base, i, |f| f.blend = m));
                            }
                            if r.clicked() && inst.blend != m {
                                inst.blend = m;
                                out.edit(clicked(), format!("{}: {}", info.name, m.name()));
                            }
                        }
                    })
                    .response
                    .on_hover_text(tr("panel.blend"));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui
                    .add(
                        egui::DragValue::new(&mut inst.mix)
                            .range(0.0..=100.0)
                            .speed(0.5)
                            .max_decimals(0)
                            .suffix(" %"),
                    )
                    .on_hover_text(tr("panel.mix"));
                ui.label("◐");
                let e = Edit {
                    changed: r.changed(),
                    committed: r.drag_stopped() || (r.lost_focus() && r.changed()),
                    dragging: r.dragged(),
                };
                out.edit(e, format!("{}: {}", info.name, tr("panel.mix_name")));
            });
        });

        // The filter's own controls.
        let mut v = match inst.params.to_value() {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        let mut c = Ctl {
            uid,
            kind,
            hist,
            hover: None,
            label: "",
        };
        let e = draw_controls(ui, st, &mut c, kind.controls(), &mut v);
        if e.changed {
            if let Ok(p) = kind.parse_params(Value::Object(v)) {
                inst.params = p;
                inst.look = None;
            }
        }
        out.edit(e, format!("{}: {}", info.name, c.label));
        if let Some(h) = c.hover {
            if let Ok(p) = kind.parse_params(Value::Object(h)) {
                out.hover = Some(hover_with(base, i, |f| f.params = p));
            }
        }

        ui.separator();
        let r = Slider::pct(tr("panel.opacity"), FILTER_OPACITY_RANGE).show(ui, &mut inst.opacity);
        out.edit(r, format!("{}: {}", info.name, tr("panel.opacity")));

        // Local adjustments: where this filter applies (§7, "Add Local Adjustment" at the bottom).
        let lo = crate::local::section(ui, inst, &mut st.local, st.has_image);
        if lo.focus {
            st.selected = Some(uid);
        }
        out.edit(lo.edit, format!("{}: {}", info.name, tr("history.local")));
        if lo.import_mask {
            out.import_mask = Some(uid);
        }
        out.ai_want = out.ai_want.or(lo.ai_want);
        out.ai_cancel |= lo.ai_cancel;
    });
    let rect = resp.response.rect;
    // A press anywhere in the section selects it (its on-image tools are shown).
    if ui.input(|inp| {
        inp.pointer.primary_pressed()
            && inp.pointer.interact_pos().is_some_and(|p| rect.contains(p))
    }) {
        st.selected = Some(uid);
    }
    ui.add_space(2.0);
    rect
}

/// "+ Add filter": a searchable menu of all filters (sorted by name). Hovering previews the filter at
/// the bottom of the stack; a click adds it with its first look.
fn add_filter_menu(
    ui: &mut Ui,
    st: &mut PanelState,
    s: &mut Settings,
    base: &Settings,
    out: &mut PanelOut,
) {
    let full = s.stack.len() >= MAX_FILTERS;
    ui.add_enabled_ui(!full, |ui| {
        let resp = ui.menu_button(format!("+ {}", tr("panel.add_filter")), |ui| {
            ui.set_min_width(220.0);
            let search = ui.add(
                egui::TextEdit::singleline(&mut st.add_search)
                    .hint_text(tr("panel.search"))
                    .desired_width(200.0),
            );
            search.request_focus();
            let q = st.add_search.to_lowercase();
            let mut kinds: Vec<FilterKind> = FilterKind::ALL
                .iter()
                .copied()
                .filter(|k| q.is_empty() || k.info().name.to_lowercase().contains(&q))
                .collect();
            kinds.sort_by_key(|k| k.info().name);
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .show(ui, |ui| {
                    for k in kinds {
                        let r = ui.selectable_label(false, k.info().name);
                        if r.hovered() {
                            let mut h = base.clone();
                            if h.add_look(k, 0).is_ok() {
                                out.hover = Some(h);
                            }
                        }
                        if r.clicked() {
                            if let Ok(uid) = s.add_look(k, 0) {
                                st.selected = Some(uid);
                                out.edit(
                                    clicked(),
                                    format!("{} {}", tr("history.add"), k.info().name),
                                );
                            }
                            st.add_search.clear();
                            ui.close();
                        }
                    }
                });
        });
        if full {
            resp.response.on_disabled_hover_text(tr("panel.stack_full"));
        }
    });
}

/// A small coloured square (for swatches and tiles).
pub fn swatch(ui: &mut Ui, c: Color32, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    ui.painter().rect_filled(r, 2.0, c);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(kinds: &[FilterKind]) -> Settings {
        let mut s = Settings::default();
        for k in kinds {
            s.add(*k).unwrap();
        }
        s
    }

    fn order(s: &Settings) -> Vec<FilterKind> {
        s.stack.iter().map(|f| f.kind()).collect()
    }

    #[test]
    fn move_filter_up_and_down() {
        use FilterKind::*;
        let mut s = stack(&[Global, Vignette, Fog, Night]);
        assert_eq!(move_filter(&mut s, 3, 0), Some(0));
        assert_eq!(order(&s), [Night, Global, Vignette, Fog]);
        assert_eq!(move_filter(&mut s, 0, 4), Some(3));
        assert_eq!(order(&s), [Global, Vignette, Fog, Night]);
        assert_eq!(move_filter(&mut s, 1, 3), Some(2));
        assert_eq!(order(&s), [Global, Fog, Vignette, Night]);
        // Dropping on itself or right below itself changes nothing.
        assert_eq!(move_filter(&mut s, 1, 1), None);
        assert_eq!(move_filter(&mut s, 1, 2), None);
        assert_eq!(move_filter(&mut s, 9, 0), None);
    }

    /// Reorder by drag is one undo step (BUILD_PLAN §12 phase 5).
    #[test]
    fn reorder_is_one_history_step() {
        use FilterKind::*;
        let mut s = stack(&[Global, Vignette, Fog]);
        let mut h = azo_ui::history::History::new("Open", s.clone());
        move_filter(&mut s, 2, 0).unwrap();
        assert!(h.commit("Move Fog up", &s));
        assert_eq!(h.steps().len(), 2);
        assert_eq!(order(&h.undo().unwrap()), [Global, Vignette, Fog]);
    }

    #[test]
    fn slider_units() {
        use azo_core::settings::Range;
        assert_eq!(
            slider_for("a", "strength", Range::new(0.0, 100.0, 0.0), false).unit,
            " %"
        );
        assert_eq!(
            slider_for("a", "rotation", Range::new(-180.0, 180.0, 0.0), false).unit,
            "°"
        );
        assert_eq!(
            slider_for("a", "gamma_r", Range::new(0.5, 2.0, 1.0), false).decimals,
            2
        );
    }
}
