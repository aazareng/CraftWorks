//! CraftWorks: this build's own identity, kept in one place so merging SolidCraft's changes stays
//! simple. Only what the person sees changes; the settings folder, the storage name and the file
//! format keep SolidCraft's names, so settings, recent files and designs carry over.

/// The name the window, the app bar, the start splash and titles show. SolidCraft's own tests
/// read their name, so they pass unchanged.
pub const APP_NAME: &str = if cfg!(test) { "SolidCraft" } else { "CraftWorks" };
