//! The window switcher and Recent Documents.
use serde_json::json;
use solidcraft_engine::Session;

use crate::SolveApp;

/// Three open designs: the switcher starts on the next one, steps round both ways, and letting
/// Ctrl go shows the one lit. Fewer than two designs: nothing opens.
#[test]
fn the_switcher_steps_round_the_open_designs_and_shows_the_lit_one() {
    let mut app = SolveApp::new(Session::default(), Default::default());
    super::step(&mut app, 1);
    assert!(app.doc_switcher.tab.is_none(), "one design: nothing to switch to");
    crate::documents::new_tab(&mut app);
    crate::documents::new_tab(&mut app);
    let tabs = crate::documents::open_designs(&app);
    assert_eq!(tabs.len(), 3);
    let shown = tabs.iter().position(|t| t.3).unwrap();
    super::step(&mut app, 1);
    assert_eq!(app.doc_switcher.tab, Some((shown + 1) % 3));
    super::step(&mut app, 1);
    super::step(&mut app, -1);
    assert_eq!(app.doc_switcher.tab, Some((shown + 1) % 3), "back one");
    // Ctrl let go (no modifiers this frame): the lit design is shown.
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
    out.textures_delta.clear();
    super::show(&mut app, &ctx);
    assert!(app.doc_switcher.tab.is_none());
    assert!(crate::documents::open_designs(&app)[(shown + 1) % 3].3, "the lit one is shown");
}

/// Ctrl+R opens Recent Documents and closes it again.
#[test]
fn ctrl_r_toggles_recent_documents() {
    let mut app = SolveApp::new(Session::default(), Default::default());
    app.run("ui.recent", json!({})).ok();
    crate::keymap::press(&mut app, "Ctrl+R", false);
    let open = app.doc_switcher.recent;
    crate::keymap::press(&mut app, "Ctrl+R", false);
    assert_ne!(app.doc_switcher.recent, open, "Ctrl+R toggles it");
}
