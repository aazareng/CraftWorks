//! CraftWorks: the SolidWorks-style window switcher and Recent Documents, each a row of the
//! designs' pictures.
//!
//! - **Ctrl+Tab** (and Ctrl+Shift+Tab) opens the switcher over the view on the open designs, the
//!   next one lit; each Tab while Ctrl is held steps on, and letting Ctrl go shows the lit one.
//! - **Ctrl+R** opens Recent Documents: a click opens a design; Esc or a click elsewhere closes it.
//! - From either, a picture dragged into the view inserts that design into the design shown, as a
//!   linked component (`component.insert_design`), placed where it is let go on the ground plane.

use egui::{Pos2, Rect, vec2};
use serde_json::json;

use crate::SolveApp;
use crate::ui_kit::{Container, Surface};

/// What is open, and a picture being dragged out of it.
#[derive(Default)]
pub struct DocSwitcher {
    /// The switcher is open on the open designs, this one (its place in the list) lit.
    tab: Option<usize>,
    /// Recent Documents is open.
    recent: bool,
    /// A design's file being dragged to the view, and where the drag began.
    drag: Option<(String, Pos2)>,
}

/// A picture's size in points.
const TILE: egui::Vec2 = egui::vec2(132.0, 100.0);

/// Ctrl+Tab (`step` 1) or Ctrl+Shift+Tab (-1): open the switcher, or step on.
pub(crate) fn step(app: &mut SolveApp, step: i32) {
    let tabs = crate::documents::open_designs(app);
    if tabs.len() < 2 {
        return;
    }
    app.doc_switcher.recent = false;
    let at = app.doc_switcher.tab.unwrap_or_else(|| tabs.iter().position(|t| t.3).unwrap_or(0));
    let n = tabs.len() as i32;
    app.doc_switcher.tab = Some(((at as i32 + step).rem_euclid(n)) as usize);
}

/// Ctrl+R: Recent Documents, or closed when it is open.
pub(crate) fn toggle_recent(app: &mut SolveApp) {
    app.doc_switcher.tab = None;
    app.doc_switcher.recent = !app.doc_switcher.recent;
}

/// Each frame: the open popup, Ctrl let go, and a picture being dragged.
pub(crate) fn show(app: &mut SolveApp, ctx: &egui::Context) {
    // The switcher: Ctrl let go shows the lit design.
    if let Some(at) = app.doc_switcher.tab {
        if !ctx.input(|i| i.modifiers.ctrl || i.modifiers.command) {
            app.doc_switcher.tab = None;
            if let Some((i, _, _, shown)) = crate::documents::open_designs(app).get(at).cloned()
                && !shown
            {
                crate::documents::switch(app, i);
            }
            return;
        }
        let tabs = crate::documents::open_designs(app);
        let items: Vec<(String, Option<String>)> = tabs.iter().map(|(_, name, path, _)| (name.clone(), path.clone())).collect();
        popup(app, ctx, "sc_doc_switcher", "Windows", &items, Some(at));
        finish_drag(app, ctx);
        return;
    }
    if app.doc_switcher.recent {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.doc_switcher.recent = false;
            return;
        }
        let items: Vec<(String, Option<String>)> = app
            .home
            .recent
            .iter()
            .take(12)
            .map(|p| (std::path::Path::new(p).file_stem().map_or_else(|| p.clone(), |s| s.to_string_lossy().into_owned()), Some(p.clone())))
            .collect();
        let (clicked, rect) = popup(app, ctx, "sc_recent_docs", "Recent Documents", &items, None);
        if let Some(path) = clicked {
            app.doc_switcher.recent = false;
            crate::home::open_recent(app, &path);
            return;
        }
        // A click outside closes it (not the end of a drag out of it).
        let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p)));
        if outside && app.doc_switcher.drag.is_none() {
            app.doc_switcher.recent = false;
        }
    }
    finish_drag(app, ctx);
}

/// One popup: a title and a row of pictures with their names, `lit` outlined. Returns the file of
/// a picture clicked (not dragged), and where the popup is.
fn popup(app: &mut SolveApp, ctx: &egui::Context, id: &str, title: &str, items: &[(String, Option<String>)], lit: Option<usize>) -> (Option<String>, Rect) {
    let arts: Vec<Option<crate::ui_kit::PreviewArt>> =
        items.iter().map(|(_, path)| path.as_deref().and_then(|p| crate::home::picture_art(app, ctx, p))).collect();
    let screen = ctx.content_rect();
    let mut clicked = None;
    let mut started: Option<(String, Pos2)> = None;
    let per_row = ((screen.width() - 80.0) / (TILE.x + 8.0)).floor().clamp(1.0, 6.0) as usize;
    let resp = Container::new(ctx, Surface::Popup)
        .area(egui::Id::unique(id))
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, -40.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(title).strong());
            ui.add_space(4.0);
            for (row, chunk) in items.chunks(per_row).enumerate() {
                ui.horizontal(|ui| {
                    for (k, (name, path)) in chunk.iter().enumerate() {
                        let i = row * per_row + k;
                        ui.vertical(|ui| {
                            ui.set_width(TILE.x);
                            let (rect, r) = ui.allocate_exact_size(TILE, egui::Sense::click_and_drag());
                            let t = solidcraft_theme::Tokens::get();
                            ui.painter().rect_filled(rect, 6.0, t.field);
                            crate::ui_kit::file_preview(ui, r.id.with("preview"), rect.shrink(4.0), arts.get(i).copied().flatten(), r.hovered(), 1.0);
                            if lit == Some(i) || r.hovered() {
                                ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
                            }
                            crate::scenario::publish_handle(&format!("{id}:{i}"), rect.center());
                            ui.add(egui::Label::new(egui::RichText::new(name).small()).truncate());
                            if let Some(path) = path {
                                let r = r.on_hover_text(format!("{path}\nDrag into the view to insert it"));
                                if r.drag_started() {
                                    started = Some((path.clone(), rect.center()));
                                } else if r.clicked() {
                                    clicked = Some(path.clone());
                                }
                            }
                        });
                    }
                });
            }
        });
    if let Some(s) = started {
        app.doc_switcher.drag = Some(s);
    }
    (clicked, resp.response.rect)
}

/// A picture being dragged: drawn under the pointer; let go over the view, its design is inserted
/// there.
fn finish_drag(app: &mut SolveApp, ctx: &egui::Context) {
    let Some((path, _)) = app.doc_switcher.drag.clone() else { return };
    let (pos, down) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
    if down {
        if let Some(p) = pos {
            let t = solidcraft_theme::Tokens::get();
            let name = std::path::Path::new(&path).file_stem().map_or_else(|| path.clone(), |s| s.to_string_lossy().into_owned());
            ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("sc_doc_drag")))
                .text(p + vec2(12.0, 12.0), egui::Align2::LEFT_TOP, format!("+ {name}"), egui::FontId::proportional(t.font_label), t.accent);
        }
        return;
    }
    app.doc_switcher.drag = None;
    let Some(p) = pos else { return };
    let Some(view) = app.viewport.rect.filter(|r| r.contains(p)) else { return };
    insert_at(app, &path, view, p);
    app.doc_switcher.recent = false;
    app.doc_switcher.tab = None;
}

/// Insert the design at `path` into the design shown, linked, where the ray under `p` meets the
/// ground plane (Z = 0), or at the origin when the view looks along it.
fn insert_at(app: &mut SolveApp, path: &str, view: Rect, p: Pos2) {
    if app.session.path.as_deref().is_some_and(|own| crate::documents::same_path(own, path)) {
        app.set_status("A design can't be inserted into itself", true);
        return;
    }
    let proj = crate::viewport::projection(app, view);
    let (o, dir) = proj.ray(p);
    let t = if dir.z.abs() > 1e-9 { -o.z / dir.z } else { f64::NAN };
    let at = if t.is_finite() && t > 0.0 { o + dir * t } else { solidcore_record::Vec3::ZERO };
    match app.run("component.insert_design", json!({"path": path, "translate": [at.x, at.y, at.z]})) {
        Ok(_) => app.set_status(format!("Inserted {}", std::path::Path::new(path).file_name().map_or_else(|| path.into(), |n| n.to_string_lossy())), false),
        Err(e) => app.set_status(format!("Insert: {e}"), true),
    }
}

#[cfg(test)]
#[path = "doc_switcher_tests.rs"]
mod tests;
