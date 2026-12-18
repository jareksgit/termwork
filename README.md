# Termwork

Termwork is a mobile-first contract overview built with Dioxus 0.7. Its dashboard
shows recurring costs and upcoming cancellation deadlines; the contract list,
contract details, and cost analysis are separate router pages.

## Run locally

```bash
dx serve
```

## Build the PWA

The original SVG is in `assets/icons/`. Dioxus copies the manifest and PNG
icons from `assets/pwa/public/` into the web bundle. The service worker, its
registration script, and the PWA build script are in `assets/pwa/`.

With Dioxus CLI 0.7 and Node.js 22, run:

```bash
dx build --platform web --release --locked
node assets/pwa/build-pwa.mjs
```

Deploy `target/termwork-pwa/public/` as a single release on an HTTPS site.
The build defaults to the domain root. For a subpath, set
`TERMWORK_BASE_PATH=/termwork` before building. The GitHub Pages workflow
sets this from the Pages configuration. Serve existing files directly and use
`index.html` as the fallback for application routes. Configure `sw.js` to revalidate on each request
(`Cache-Control: no-cache`).

Open the deployed app online once to prepare offline access. Each new service
worker caches and verifies its entire release before it activates. The app
checks for updates on launch, when it returns to the foreground, and after
reconnecting. Once a release is ready, an open app reloads automatically when
it is visible and no dialog is open. Older release files stay available to
pages that are still using them. Contract data stays in local storage and
unsaved new-contract drafts survive reloads in the window's session storage.
An app window running a release from before automatic updates were introduced
may need to be reopened once after the new worker activates.

## Structure

- `src/features/contracts/models.rs` defines contracts, billing terms, reminders,
  documents, and calculates contract periods and cancellation deadlines.
- `src/features/settings/models.rs` defines languages, color schemes, currencies,
  and date formats.
- `src/features/contracts/store.rs` manages contract state and local persistence.
- `src/features/contracts/mock.rs` provides sample contracts for mock mode.
- `src/components/` contains the shared shell and reusable UI components.
- `src/views/` contains separate dashboard, contract list/detail, create form,
  and analytics pages.
- `assets/token.css` defines light/dark-aware design tokens with `light-dark()`.
- `assets/main.css` contains layout and component styles.

## Localization

The app uses `dioxus-i18n` with embedded Fluent resources in
`locales/de.ftl` and `locales/en.ftl`. German is the default language.
The language selection is saved locally and takes effect immediately.

To add a language, add a Fluent file with the same message keys and register
the language, locale identifier, and resource in `Language` in
`src/features/settings/models.rs`. Use `t!` for UI messages and named Fluent
arguments for dynamic values. Run `cargo test --locked` to validate the
translation resources.

