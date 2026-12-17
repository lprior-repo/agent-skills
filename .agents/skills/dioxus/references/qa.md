# Dioxus UI checks

Define the observable transition first: starting route and state, user action, expected visible result, and what should survive navigation or reload. Use a disposable fixture for writes. Don't submit real transactions, change shared data or reuse a personal browser profile without authorization.

## Reach the intended build

Use the project's existing test server or, when authorized, run its documented web command (`dx serve --platform web` for a standard web target). Match any **compile-time** base path when starting it. Set `APP_URL` to the actual full URL including the mount prefix and appropriate trailing slash, not just the origin. Stop only servers you started.

An HTTP success can still be the rebuild shell or inert server-rendered HTML. Wait within a bounded deadline for the overlay to disappear and the expected route content to appear. Prefer an app-defined hydration marker if present; stable DOM alone doesn't prove handlers attached. Confirm interactivity through a real action. After a rebuild, reestablish the initial state rather than assuming the previous interaction survived.

## Inspect with CDP

For a web app, `dioxus-agent-rs` defaults to CDP; ChromeDriver is not needed for this path. Resolve the installed executable from PATH or the project's configured location. Check its `--help` for version-specific subcommands and options. With `APP_URL`, `SELECTOR` (a CSS selector) and `SHOT` (a private output path) set, choose the relevant probe:

```sh
dioxus-agent-rs --url "$APP_URL" dom
dioxus-agent-rs --url "$APP_URL" --json title
dioxus-agent-rs --url "$APP_URL" eval 'document.body.dataset.hydrated'
dioxus-agent-rs --url "$APP_URL" screenshot "$SHOT"
dioxus-agent-rs --url "$APP_URL" click "$SELECTOR"
```

Keep automatic waiting enabled. Use `--no-auto-wait` before the subcommand only to inspect a deliberate loading or failure state. The `eval` example is meaningful only if the app sets that marker. Use read-only observations; never inject the expected DOM or set application state to simulate success.

**Separate CLI invocations may open fresh pages.** A successful `click` exit status and a subsequent `dom` invocation do not establish an in-memory transition. For forms, navigation, or before/after evidence, use a confirmed persistent session or keep one Playwright page throughout. Don't infer input syntax from a command named `text`; use a locator's `fill` for editable fields.

## Assert the transition in Playwright

Use the suite's configured server and isolated browser context. For deterministic runs prefer a non-watching build if supported. Reuse a server only if it serves the intended revision and base path. Locate controls by accessible role and name or label, falling back to stable test IDs. Wait on the actual app's readiness signal and overlay locator when available, not a fixed sleep or network silence.

Example for the counter component on a fresh page, with `appUrl` supplied by the fixture:

```ts
await page.goto(appUrl);
const initial = page.getByRole('button', { name: 'Count: 0', exact: true });
await expect(initial).toBeVisible();
await initial.click();
await expect(page.getByRole('button', { name: 'Count: 1', exact: true })).toBeVisible();
await expect(initial).toHaveCount(0);
```

Use retrying locator assertions for visible changes and `expect.poll` for computed values. Retry observations, not writes. For routing, assert both the URL (including prefix) and destination content; exercise back or deep-link reload if relevant. For forms, check validation and retained input on failure as well as successful submission. Reset persistent fixtures explicitly when a new browser context alone won't isolate them.

For visual claims, capture and **inspect** the rendered state at the relevant viewport after the transition. Check clipping, overlap, focus visibility and whether an overlay intercepts interaction. For canvas content inspect pixels or a screenshot, not just the canvas element. Keep sensitive HTML, screenshots and logs out of reports.

## Diagnose and report

- **Shell or blank page:** compare the requested path with the serve configuration; inspect build errors, asset/WASM responses and browser exceptions before extending timeouts.
- **Visible but inert:** distinguish SSR markup from hydration, check for an intercepted click or disabled control, then inspect handler execution and reactive reads.
- **State disappears:** distinguish a new session, hot reload or component remount from a failed update. Check stable keys and where the owning signal is created.

Report the tested route, action, expected versus observed result and relevant evidence (DOM text, URL, inspected screenshot or error). Mark a missing prerequisite as blocked and unexecuted cases as unverified. A build, title, HTTP response or screenshot file alone is not a UI pass.