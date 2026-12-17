---
name: makepad
description: "Build, debug or migrate Makepad 2.0 Rust UIs: makepad-widgets, script_mod!, Splash, AppMain, events, layout, themes, Animator, shaders, vector graphics, hot reload and profiling. Makepad 布局、组件、动画与迁移。"
---

# Makepad 2.0

Start with the workspace's pinned revision, existing widget and target platform. Check a nearby working example before copying an API. Some examples below reflect development revisions; the actual crate and features decide what is supported. Do not mix older `live_design!` examples into `script_mod!` code by accident.

## Select the smallest useful reference

| Question | Reference |
| --- | --- |
| Entry point, `app_main!`, Rust integration, media, build, hot reload or WASM | [Application structure](references/app-structure.md) |
| Property syntax, imports, identifiers, `:=` versus `:` | [DSL](references/dsl.md) |
| Expressions, functions, templates and inline scripting | [Splash](references/splash.md) |
| `Walk`, `Layout`, Fill/Fit, flow, sizing, scrolling | [Layout](references/layout.md) |
| Choose a component, container or list | [Widgets](references/widgets.md) |
| `MatchEvent`, actions, input, callbacks and communication | [Events](references/events.md) |
| Colors, typography and variants | [Theme](references/theme.md) |
| Hover, focus, groups, easing, transitions or loops | [Animation](references/animation.md) |
| SVG paths, drawing and tweens | [Vector](references/vector.md) |
| `draw_bg`, `draw_text`, `Sdf2d` and instance variables | [Shaders](references/shaders.md) |
| Missing controls, runtime script failures and broken interactions | [Troubleshooting](references/troubleshooting.md) |
| Frame costs, allocations, batching and profiling | [Performance](references/performance.md) |
| Existing 1.x applications or legacy syntax | [Migration](references/migration.md) |

## Make one decision at a time

- **Ownership:** keep local interaction state near the widget. Lift shared state to the nearest owner that can update all dependents. Let actions describe intent and keep a single update path. Own menus and popups at a level that can draw outside the trigger's clip. Route background results through the project's UI event bridge.
- **Layout:** follow the space allocated by the parent, then the child's requested size and flow. Check clipping and hit areas before changing a shader. A child filling an unconstrained axis cannot resolve an ambiguous parent size by itself. Prefer the project's themes and reusable templates over repeated values.
- **Drawing:** decide what the next frame should display. Confirm that changing state requests the necessary redraw and that the shader actually uses the changed value. Check animator support on the target widget. Use a supported wrapper for an unsupported label; choose a tween for an independently animated vector property.
- **Components:** split when a state owner and a reusable visual element change for different reasons. Avoid separate abstractions for a one-off arrangement. Use the framework's own sizing and rendering rules, not assumptions about a browser or platform-native widgets.

Example: a button registers clicks but never highlights. Verify pointer events, state selection, the animated property and the pixel function in that order. If the value changes but is never consumed by the shader, a new event handler will not fix it.

## Verify at the affected surface

Use the project's scoped build and launch path. For changed interactions exercise them in the running UI and check the rendered result, focus and recovery. For layout changes compare constrained and roomy sizes; for regressions compare the same scene and build settings. Check target-specific keyboard, touch, scaling and accessibility behavior where relevant. Distinguish what was compiled from what was observed and state any unsupported target explicitly.
