---
name: dioxus
description: "Build, migrate, debug or test Dioxus 0.7 apps: RSX, signals and stores, routing, SSR hydration, dx, and Dioxus UI checks with dioxus-agent-rs over CDP or Playwright. Not generic Rust, CSS or browser automation."
---

# Dioxus 0.7

Check the app crate's resolved Dioxus version, enabled features and renderer before choosing APIs. Match its launch command, route prefix and asset pipeline. Web hydration advice doesn't apply to a native renderer without a browser target.

For runtime debugging, UI verification or browser tests, use [Dioxus UI checks](references/qa.md). For a code question, answer from the relevant API and project context without starting a server.

## State and rendering

- Use `#[component]` and return `Element` from `rsx!`. Keep hooks unconditional and in the same order on every render, before early returns. Give repeated children stable keys from item identity, not positions, so local state follows items through reordering.
- Start with `use_signal` for owned mutable state, including simple lists. Replace legacy `use_state` rather than mixing generations of hooks. Use `use_store` with `#[derive(Store)]` for structured models when consumers need to subscribe to individual fields instead of the whole value.
- Use plain `PartialEq` props for snapshots, `ReadSignal<T>` for a live read-only input, and `EventHandler<T>` to send intent back to the owner. Pass a writable `Signal<T>` only when the child owns that editing capability. Equal props can skip a parent-driven update; reading a signal during render independently subscribes the component.
- Use `value()` for a cloned value, `.read()` for borrowed access and `.peek()` for deliberately untracked reads. End guards before writing or awaiting. Prefer `use_memo` for derived values and `use_effect` for synchronization with external systems; avoid writing to a dependency while rendering or in a self-triggering effect.

```rust
use dioxus::prelude::*;

#[component]
fn Counter() -> Element {
    let mut count = use_signal(|| 0_u32);
    rsx! {
        button {
            onclick: move |_| count += 1,
            "Count: {count}"
        }
    }
}
```

## Data, navigation and assets

- Use `use_resource` for reactive async reads. Read the request key in the tracked computation, not only in a captured snapshot. Distinguish pending, failure, empty and populated states. Start independent reads before branching on their results to avoid waterfalls. Trigger mutations from explicit events, not a resource that can rerun.
- For fullstack SSR, use `use_server_future` for serializable initial data shared across hydration. Place pending work under a `SuspenseBoundary` where appropriate. Keep server and first client render deterministic; defer browser-only state until mount. Treat server functions as remote entry points: validate inputs and enforce authorization on the server.
- Use `#[derive(Routable)]`, `Router::<Route> {}` and typed `Link` destinations for in-app navigation. Render nested routes through the layout's `Outlet::<Route> {}`. If a direct reload fails but navigation works, distinguish host fallback configuration from router matching and the deployment base path.
- With the 0.7 CLI's automatic Tailwind integration, the input `tailwind.css` contains `@import "tailwindcss";`. Load the generated stylesheet in the root RSX with `document::Stylesheet { href: asset!("/assets/tailwind.css") }` when that is the configured output. Keep class names discoverable by the scanner. Don't introduce a second pipeline if the app already builds CSS.

Use the project's wrapper when present. Otherwise `dx serve` runs development mode, `dx translate --raw '<div class="note">Hello</div>'` converts HTML to RSX, and `dx bundle` packages the app. Match CLI options to the installed version and target.