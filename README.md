# Termwork

Termwork is a mobile-first contract overview built with Dioxus 0.7. Its dashboard
shows recurring costs and upcoming cancellation deadlines; the contract list,
contract details, and cost analysis are separate router pages.

## Run locally

```bash
dx serve
```

## Structure

- `src/domain.rs` defines categories, contracts, billing terms, cancellation
  rules, reminders, and documents.
- `src/features/contracts/store.rs` manages contract state and local persistence.
- `src/features/contracts/mock.rs` provides sample contracts for mock mode.
- `src/components/` contains the shared shell and reusable UI components.
- `src/views/` contains separate dashboard, contract list/detail, create form,
  and analytics pages.
- `assets/token.css` defines light/dark-aware design tokens with `light-dark()`.
- `assets/main.css` contains layout and component styles.

