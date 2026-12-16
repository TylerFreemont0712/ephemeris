---
name: blender-part-pipeline
description: Model, texture and export Ephemeris rocket/aircraft parts in Blender through the Blender MCP so they match the physics definitions in data/parts.toml. Use when asked to make a part look better, model a new part, or produce glTF assets for the game.
---

# Blender part pipeline

The physics in `data/parts.toml` is the source of truth. A model must match its part's
`length`, `radius_top` and `radius_bottom` exactly, so what the player sees is what the physics flies.

## Before you start
1. Call `mcp__blender__get_addon_status`. If Blender is not connected, ask the user to open
   Blender and click *Start MCP Server* in the MCP for Blender sidebar panel.
2. Read the part's entry in `data/parts.toml` and note its dimensions in metres.

## Modelling conventions
- Units are metres, with 1 Blender unit = 1 m. The scene unit scale is 1.0.
- Blender is Z-up, the game is Y-up. Model along Blender **+Z** and export glTF with
  *+Y Up* enabled (the default), so +Z becomes game +Y = up the stack.
- **Origin at the bottom centre** of the part (`y0` in the game). The part spans
  z ∈ [0, length].
- The outer silhouette must stay within the radius envelope (fins and other radial parts excepted).
- Budget: under 20k triangles for a stack part, under 5k for radial parts. Use bevels and normal maps for detail.
- Materials: Principled BSDF only (it exports cleanly to glTF PBR). Look up nodes by type, not by name.
- Name the object after the part `id`, for example `tank_s1`.

## Export
- File: `assets/parts/<part id>.glb` (glTF binary), selected object only, with +Y up and modifiers applied.
- Use `mcp__blender__look` to check the result from a couple of angles before exporting.

## Status
The renderer still draws procedural meshes (`crates/eph-app/src/meshgen.rs`). Loading
`assets/parts/*.glb` is a planned M6 task: add a `gltf` loader that falls back to the
procedural mesh when no asset exists. Until then, exported models are stored for later use.
