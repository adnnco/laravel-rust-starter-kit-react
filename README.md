# Laravel for Rust Starter Kit (Inertia & React)

<p align="center">
    <a href="https://github.com/adnnco/laravel-rust-starter-kit-react/actions/workflows/ci.yml"><img src="https://github.com/adnnco/laravel-rust-starter-kit-react/actions/workflows/ci.yml/badge.svg?branch=main" alt="Build Status"></a>
    <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.99%2B-orange" alt="Rust 1.99+"></a>
    <a href="https://react.dev"><img src="https://img.shields.io/badge/react-19-61dafb" alt="React 19"></a>
    <a href="https://opensource.org/licenses/MIT"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License"></a>
</p>

**Laravel for Rust Starter Kit (Inertia & React)** is a type-safe [Laravel for Rust](https://laravel.com/rust/docs) skeleton with authentication and account settings already built. It pairs a Rust backend with [Inertia](https://laravel.com/rust/docs/inertia), React 19, TypeScript, Tailwind CSS, and [shadcn/ui](https://ui.shadcn.com).

## Getting Started

> **Requires [Rust 1.99+](https://www.rust-lang.org/tools/install), [Node.js](https://nodejs.org) 22.18+, 24.11+, or 26+, and [PostgreSQL](https://www.postgresql.org/download/)**.

Create your application from this template using the [GitHub CLI](https://cli.github.com):

```bash
gh repo create example-app --template adnnco/laravel-rust-starter-kit-react --private --clone
```

Or clone the repository directly:

```bash
git clone https://github.com/adnnco/laravel-rust-starter-kit-react.git example-app
```

### Initial Setup

Navigate to your project and create the environment file:

```bash
cd example-app
cp .env.example .env
```

Set `DATABASE_URL` in `.env` to your PostgreSQL database, then complete the setup:

```bash
# Install the frontend dependencies
npm install

# Generate the application key
cargo run -- key:generate

# Run the migrations
cargo run -- migrate

# Start the development server
npm run dev
```

Visit <http://localhost:8000> once the server is up.

The default `log` mailer writes emails to the application's log output instead of sending them. Look there for verification and password reset links.

### Optional: Test User

Run the seeder to create a verified user. You can then log in as `test@example.com` with the password `password`:

```bash
cargo run -- db:seed
```

### Verify Installation

Run the test suite to ensure everything is configured correctly:

```bash
cargo test
```

Tests need a running PostgreSQL server. They use numbered copies of the database in `DATABASE_URL`, so the database user needs permission to create databases.

## Available Tooling

### Development
- `npm run dev` - Starts the server, queue worker, and Vite concurrently
- `cargo run -- list` - Lists the application's console commands
- `cargo run -- route:list` - Lists the registered routes

### Code Quality
- `cargo fmt` - Formats the Rust code
- `cargo clippy --all-targets` - Lints the Rust code
- `npm run check` - Checks frontend linting and formatting
- `npm run check:fix` - Fixes frontend linting and formatting

### Testing
- `cargo test` - Runs the test suite
- `npm run types:check` - Typechecks the frontend

### Production
- `npm run build` - Builds the frontend assets
- `npm run build:ssr` - Builds the frontend assets and the server-side rendering bundle
- `npm run ssr` - Starts the server-side rendering server
- `cargo build --release` - Builds the application binary

To use server-side rendering, set `INERTIA_SSR=true` and run `npm run ssr` alongside the application. See the [deployment guide](https://laravel.com/rust/docs/deployment) for environment settings, queue workers, and the files your server needs.

## Project Structure

| Path | Contents |
| --- | --- |
| `src/app.rs` | Application configuration |
| `src/routes/` | Web, API, and broadcast channel routes |
| `src/http/handlers/` | Request handlers, grouped by resource |
| `src/models/` | Models and factories |
| `database/` | Migrations and seeders |
| `resources/js/pages/` | Inertia page components |
| `resources/js/routes/` | URLs used by frontend links and forms |
| `tests/` | Feature tests |

The URLs in `resources/js/routes/` are written by hand. When you change a URL in `src/routes/web.rs`, update it there too.

## Contributing

Report bugs and suggest features in this repository's [issues](https://github.com/adnnco/laravel-rust-starter-kit-react/issues). For problems with the framework itself, use the [Laravel for Rust issues](https://github.com/laravel/rust/issues).

## License

**Laravel for Rust Starter Kit (Inertia & React)** is open-sourced software licensed under the **[MIT license](https://opensource.org/licenses/MIT)**.
