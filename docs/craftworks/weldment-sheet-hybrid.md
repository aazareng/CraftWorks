# CraftWorks plan: formed-sheet weldment members

Status: planning (2026-11-28). Nothing below is built yet except where marked **exists**.

## Goal

Frame members whose profile is a **formed sheet section**: a channel, angle, hat, Z or C made by
bending one sheet of constant thickness. Each such member is a weldment member (sketch lines,
corners, trims, cut list) **and** a sheet-metal part that flattens on its own into a blank with
bend lines, so a frame of formed parts can be cut and bent from flat stock.

## What SolidCraft already has

- **exists** `frame.member`: members along sketch lines from a profile library (`frame.profile.*`,
  `crates/doc/src/frame.rs`, `profile_kinds()`), corners, trims, `groups`, and `continuous` (one
  member along tangent lines and arcs; the Frame Member dialog's **Merge tangent segments**).
- **exists** `sheet.recognize`: reads a body that is already sheet metal (one thickness, bends with
  their radius) as one sheet.
- **exists** `sheet.flat_pattern {body}`: one body's flat outline, cut-outs, bend lines and bend
  table; `sheet.export_dxf` writes it.

## Steps

1. **Formed profiles in the library.** New profile kinds whose section is a bent strip:
   `formed_channel`, `formed_angle`, `formed_hat`, `formed_z`, `formed_c` (lipped). Dimensions:
   the outside sizes plus `thickness` and `inside_radius` (and lip length where it has one). The
   section is drawn as the strip's centreline offset by half the thickness each side, with every
   corner a bend of that radius, so the extruded member is exactly a constant-thickness sheet.
   Hook: `ProfileKind` gains `formed: bool` (or the kind name says it); nothing else changes.
2. **Member bodies know they are sheet.** A frame member built from a formed profile records, per
   body, `{thickness, inside_radius, k_factor?}` (the profile's), so step 3 needs no guessing.
   Hook: a field on the frame member's built bodies (in the model state, not the design file, so
   it is rebuilt from the profile and needs no format change).
3. **Flatten one member.** On a formed member's body: Flat Pattern runs `sheet.recognize` on that
   body with the profile's thickness and radius, then `sheet.flat_pattern {body}`. A member's end
   cuts (mitres, copes, trims) come through as cut-outs on the blank's ends. Context menu on the
   body and on its cut-list row: **Flat Pattern**, **Export DXF**.
4. **Cut list.** A formed member's cut-list row shows its blank size (flat width × length) and its
   bend count beside the usual length, so stock can be ordered as sheet.
5. **Continuous formed members.** With **Merge tangent segments**, a formed member along a bent
   path is a rolled section; it flattens only where the path is straight in one plane. Refuse with
   a clear message otherwise (first version).

## Order and size

Step 1 is self-contained (profiles + tests), then 3 (uses existing commands), then 2 and 4.
Each step is its own commit in CraftWorks; step 1 could also be offered to SolidCraft as a profile
library addition.
