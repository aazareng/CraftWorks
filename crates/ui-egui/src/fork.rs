//! CraftWorks: this build's own identity, kept in one place so merging SolidCraft's changes stays
//! simple. Only what the person sees changes; the settings folder, the storage name and the file
//! format keep SolidCraft's names, so settings, recent files and designs carry over.

/// The name the window, the app bar, the start splash and titles show. SolidCraft's own tests
/// read their name, so they pass unchanged.
pub const APP_NAME: &str = if cfg!(test) { "SolidCraft" } else { "CraftWorks" };

/// Where Report a Bug files a report: a new issue on CraftWorks' own repository, opened in the
/// browser for the person to review and submit (nothing is uploaded by the app).
pub const ISSUE_URL: &str =
    if cfg!(test) { "https://github.com/tangency-labs/solidcraft/issues/new" } else { "https://github.com/aazareng/CraftWorks/issues/new" };

/// Whether reports may go to SolidCraft's ticket server (tickets.solidcraft.io). Off in CraftWorks:
/// its reports go to [`ISSUE_URL`] instead.
pub const SOLIDCRAFT_TICKETS: bool = cfg!(test);

/// Parts dragged stay where they were dragged, as in SolidWorks: the Capture Position question
/// is answered "capture" by itself (Undo still takes a drag back). SolidCraft's tests keep asking.
pub const AUTO_CAPTURE: bool = !cfg!(test);

/// Ctrl+Tab opens the window switcher with pictures (`doc_switcher`), as SolidWorks does; in
/// SolidCraft's tests it steps the tab at once, as SolidCraft does.
pub const DOC_SWITCHER: bool = !cfg!(test);
