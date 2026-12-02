# CraftWorks

A personal, SolidWorks-flavoured build of [SolidCraft](https://github.com/tangency-labs/solidcraft),
kept on the branch `my-solidworks-tools` of github.com/aazareng/CraftWorks. SolidCraft's code is MIT
OR Apache-2.0; its look (UI kit, icons, theme, name and logo) is under LICENSE-BRAND, which allows
this build for personal use but not distributing it to others without the maintainers' permission.

## Why CraftWorks exists

CraftWorks began as SolidWorks-style tools added to SolidCraft, meant to go back into it. The first
one offered was turning a part by dragging it with the right mouse button
([tangency-labs/solidcraft#23694](https://github.com/tangency-labs/solidcraft/pull/23694), for
[#22923](https://github.com/tangency-labs/solidcraft/issues/22923)). SolidCraft's maintainers
declined it: SolidCraft keeps one way to do each task, and a part is already turned by selecting
it, pressing M and using the Move tool's rotate handles.

That is a fair choice for SolidCraft, and it is the point where CraftWorks takes its own road. People
who design in SolidWorks every day expect to grab a part and turn it with the right mouse button, and
expect more than one route to a result: a shortcut bar at the pointer, mates offered beside the
cursor, a key that rebuilds. One way to do each thing keeps a tool simple to learn; meeting the habits
that experienced CAD users already have keeps them fast. CraftWorks is built for the second.

So CraftWorks is developed alongside SolidCraft rather than inside it. It takes in SolidCraft's
improvements as they come, keeps its own SolidWorks-style workflow on top, and offers back whatever
SolidCraft wants to take.

## Taking a new SolidCraft version

```
powershell -File scripts\craftworks\sync.ps1
```

It merges SolidCraft's `main` into `my-solidworks-tools`, runs CraftWorks' tests and builds
`target\release\solidcraft.exe`. Git re-applies our changes and stops only where SolidCraft changed
the same lines as we did; `git rerere` (on in this clone) remembers each resolution and repeats it
next time. Resolve what it lists, `git add`, `git commit`, and run the script again.

## Windows installer

```
powershell -File scripts\craftworks\package-windows.ps1
```

Builds the app and CLI with a static C runtime and packages them with WiX v5 into
`dist\release\craftworks-<version>-windows-x64.msi`, a portable zip and the plain
`CraftWorks-<version>-windows-x64.exe`. The MSI is CraftWorks' own product (name, UpgradeCode,
install folder, registry key), so it installs next to a SolidCraft install instead of replacing it.
The `.sc` file type and `solidcraft://` links are still registered under SolidCraft's ProgIds, so
whichever of the two was installed last opens them. The files are unsigned; SmartScreen asks for
**More info**, then **Run anyway**.

Publish them as a GitHub release of this repository, not as files in git:

```
gh release create craftworks-v<version> dist\release\craftworks-*.msi dist\release\craftworks-*-portable.zip --title "CraftWorks <version>" --notes "..."
```

The build carries SolidCraft's MIT OR Apache-2.0 code and CraftWorks' own app icon and name. The
SolidCraft look (LICENSE-BRAND) allows personal builds; distributing a modified build under the
SolidCraft name, logo or app icon needs the maintainers' permission, which is why the installer and
the app say CraftWorks.
## Keeping updates cheap

- New behaviour goes in **our own files** (below), reached from SolidCraft's code through a call or
  two. Never copy a SolidCraft file to change it.
- Wording goes in **`assets/locales/fork/en.json`** (English shown by the app, switched on in
  `crates/ui-egui/src/i18n.rs`), never in `assets/locales/en.json`. Keep `{placeholders}` as they are.
- The app's shown name is `crates/ui-egui/src/fork.rs` `APP_NAME`. Settings folder, storage name and
  file format keep SolidCraft's names, so settings and designs carry over.
- SolidCraft's tests keep passing unchanged (they read SolidCraft's English and name).

## Our own files

| File | What |
|---|---|
| `crates/ui-egui/src/pick_card.rs` | pick card (mates around a part, cross menu) and breadcrumbs |
| `crates/ui-egui/src/quick_constrain.rs` | quick-mate bar, Width, Symmetric, Coincident with Flip |
| `crates/ui-egui/src/plane_mate.rs` | Plane Mate (Shift+P) |
| `crates/ui-egui/src/smart_edit.rs` | Smart Edit (Shift+D), into linked designs |
| `crates/ui-egui/src/drill.rs` | Drill Up/Down (Alt+Up/Down, Alt+wheel) |
| `crates/ui-egui/src/ortho.rs` | Ortho (Shift+O) |
| `crates/ui-egui/src/shortcut_bar.rs` | shortcut bar (S) |
| `crates/ui-egui/src/occurrence_rotate.rs` | right-drag turns a part |
| `crates/ui-egui/src/fork.rs` | the app's name |
| `assets/locales/fork/en.json` | CraftWorks wording (Mates, mate names, the name) |
| `assets/locales/pending/assembly-plane-mate.json` | labels of our commands |
| `crates/look/themes/craftworks.json` | the CraftWorks theme |
| `docs/craftworks/` | these notes and plans |
| `scripts/craftworks/` | the sync script and the Windows installer script |

## Hooks in SolidCraft's files

Where a SolidCraft update may conflict. Each is a few lines that call into our files.

| File | Hook |
|---|---|
| `crates/ui-egui/src/lib.rs` | `mod` lines; app state fields; `ui.*` command routing; `smart_edit::tick` |
| `crates/engine/src/cmd/edit.rs`, `schema/edit.rs` | the `ui.*` command stubs (keys) |
| `crates/ui-egui/src/keymap.rs` | default keys (S, Shift+P/O/D, Alt+arrows) |
| `crates/ui-egui/src/viewport.rs` | right-drag and Alt+wheel before navigation; selected hidden origins drawn |
| `crates/ui-egui/src/navigation.rs`, `mouse_gesture.rs`, `toolbar.rs` | right-drag ownership; Esc cancels a turn; ribbon bottom |
| `crates/ui-egui/src/occurrence_drag.rs` | `run_frame`; drag moves only the grabbed part |
| `crates/ui-egui/src/context_menu.rs` | quick-mate bar and pick card drawn each frame |
| `crates/ui-egui/src/dialogs.rs` | Hole always remembers its options |
| `assets/platforms/windows/solidcraft.wxs`, `solidcraft.en-us.wxl` | installer named CraftWorks, with its own UpgradeCode, `Program Files\CraftWorks` and `HKMU\Software\CraftWorks`, so it installs beside SolidCraft |
| `crates/ui-egui/src/dialogs_assembly.rs` | a part's origin point as a mate reference |
| `crates/ui-egui/src/dialogs_constrain.rs` | labels and icons of Centre and Align |
| `crates/ui-egui/src/dialogs_frame.rs` | Merge tangent segments checkbox |
| `crates/ui-egui/src/quick_measure.rs` | measurement summary for the breadcrumbs |
| `crates/ui-egui/src/prefs.rs`, `prefs/fields/shortcuts.rs` | our preference fields; theme count in a test |
| `crates/ui-egui/src/documents.rs`, `starting.rs`, `view_windows.rs`, `apps/solidcraft/src/main.rs` | the shown name |
| `crates/ui-egui/src/i18n.rs`, `crates/ui-text/src/lib.rs` | the wording overlay |
| `crates/doc/src/joints.rs`, `crates/engine/src/cmd/assembly_constraint.rs` | Centre and Align rules (saved in designs: those designs open fully only in CraftWorks) |
| `crates/engine/src/cmd/component*.rs`, `schema/component*.rs` | `occurrence.drag` `rotate` |
| `apps/solidcraft/Cargo.toml`, `crates/ui-egui/Cargo.toml` | `usage-stats` off by default: no usage statistics are counted or sent |
| `crates/ui-egui/src/issue_report.rs`, `issue_report/ticket.rs` | Report a Bug opens an issue on CraftWorks' repo (`fork::ISSUE_URL`); SolidCraft's ticket server off |
| `crates/ui-egui/src/prefs/fields/appearance.rs` | CraftWorks theme as the default |
| `crates/look/src/glyphs.rs` | the app bar's mark: the red C |
| `assets/icons/app/shared/source/app_icon.rs` (+ `cargo xtask app-icons` exports) | the app icon: the red C |
| `crates/doc/src/frame_paths.rs` | Merge tangent segments: curves put in path order |
| `crates/ui-egui/src/dialogs_constrain.rs` | one Coincident (Mate/Flush) in the Constrain dialog |
| `crates/ui-egui/src/smart_edit.rs` hook in a picked sketch | (own file) |
