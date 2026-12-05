# Portfolio

A server-side rendered single-page portfolio. [Live Site](https://parth-bathe.fermyon.app/)

## Tech Stack

- **Backend:** [Rust](https://rust-lang.org/), [Axum](https://github.com/tokio-rs/axum)
- **Templating:** [Askama](https://askama.rs/)
- **Frontend:** [HTMX](https://four.htmx.org/), [Alpine.js](https://alpinejs.dev/), [Tailwindcss](https://tailwindcss.com/)
- **Runtime:** [Spin](https://spinframework.dev/)
- **Hosting:** [Fermyon Cloud](https://www.fermyon.com/cloud)

## Architecture

The application is a cargo workspace consisting of four Spin components and a shared crate:

- **pages:** Renders public pages and HTML fragments.
- **admin:** Password-protected interface for managing portfolio content.
- **api:** Serves uploaded files and images.
- **fs** Static file server.
- **shared:** Common code shared across components.

Each component forwards incoming requests to an Axum router, keeping application logic independent of Spin.

## Features

- Server-side rendered pages with HTMX-powered navigation.
- Browser history support through `hx-push-url`.
- Fragment rendering for seamless page transitions.
- Alpine.js for lightweight client-side interactivity.
- Password-protected admin area using JWT authentication.
