![cover image](./static/og-image.png)

**B{rew}log** is a self-hosted specialty coffee logging platform optimised for filter brewing
enthusiasts. B{rew}log can be used for tracking roasters, roasts, brews, cafes and brewing gear.

On Add Brew, the **1 cup** (15 g / 250 ml) and **2 cups** (30 g / 500 ml) presets
fill in the coffee weight and water volume. Both values remain editable.

B{rew}log features an LLM-powered "Bag Scanning" feature, which enables it to automatically fill
roaster and coffee information using a photo of a bag. It also supports "check-ins" to log coffee
enjoyed in a cafe.

Create and edit forms keep their save actions disabled until required fields and entered values
are valid. Invalid submissions sent directly to the API still receive validation errors.

B{rew}log ships as a single Rust binary that serves a web UI, a REST API, and a CLI client. The
application uses SQLite as a backend, and will automatically create and migrate the database on
start-up.

> [!NOTE]
> This application was built almost entirely with Claude Code. I used this project as an
> excuse to explore the current state of the art in agentic coding tools. I've reviewed
> much of the code, and I'm largely responsible for the rules and the layout of the repository
> but nonetheless the vast majority of the code was written by Claude and Opus 4.6.

## Quick Start (Demo)

Before you start, you'll need an API key from [Openrouter](https://openrouter.ai).
Optionally, get a [Foursquare Places](https://foursquare.com/products/places/) API key to enable
nearby cafe search.

Then create a `docker.env` file:

```env
# You'll need an API key from OpenRouter
BREWLOG_OPENROUTER_API_KEY=sk-or-...
# I've had good results with Gemini models, but you can try 'openrouter/free' to experiment
BREWLOG_OPENROUTER_MODEL=google/gemini-3-flash-preview
# Optional Foursquare Places API key for nearby cafe search
BREWLOG_FOURSQUARE_API_KEY=fsq3...
```

You can see the full list of configuration options [below](#configuration). Once your `.env` file
is complete, start the container using the environment file

```bash
# Create a data directory to store the database
mkdir data
# Run the container
docker run \
  --rm \
  -p 3000 \
  --env-file docker.env \
  -v $PWD/data:/data \
  ghcr.io/jnsgruk/brewlog:latest
```

On first start with an empty database the server prints a one-time registration URL:

```
No users found. Register the first user at:
  http://localhost:3000/register/abc123...
This link expires in 1 hour.
```

Open that URL, choose a display name, and register a passkey. This creates an account and
signs in automatically.

### Install from Git

To build and install from source, you'll need a working Rust toolchain:

```bash
cargo install --locked --git https://github.com/jnsgruk/brewlog.git
```

Then create a `.env` file containing at least your OpenRouter API key, and start
the server:

```bash
brewlog serve
```

### CLI Authentication

To use the CLI or API for write operations, create a token via browser hand-off:

```bash
brewlog token create --name "my-cli-token"
# Browser opens → authenticate with a passkey → token printed once

export BREWLOG_URL="http://localhost:3000"
export BREWLOG_TOKEN="<token from above>"

# Create data from the CLI
brewlog roaster add --name "Radical Roasters" --country "United Kingdom"
```

Run `brewlog --help` for the full command reference.

## Configuration

All settings are read from environment variables or CLI flags. A `.env` file in the working
directory is loaded automatically via [dotenvy](https://crates.io/crates/dotenvy).

### Server (`brewlog serve`)

| Variable                   | Purpose                                                                | Default                 |
| -------------------------- | ---------------------------------------------------------------------- | ----------------------- |
| `BREWLOG_RP_ID`            | WebAuthn Relying Party ID (server domain)                              | `localhost`             |
| `BREWLOG_RP_ORIGIN`        | WebAuthn Relying Party origin (full URL)                               | `http://localhost:3000` |
| `BREWLOG_DATABASE_URL`     | Database connection string                                             | `sqlite://brewlog.db`   |
| `BREWLOG_BIND_ADDRESS`     | Server bind address                                                    | `127.0.0.1:3000`        |
| `BREWLOG_INSECURE_COOKIES` | Disable the `Secure` cookie flag (auto-enabled for localhost defaults) | `false`                 |
| `RUST_LOG`                 | Log level filter                                                       | `info`                  |
| `RUST_LOG_FORMAT`          | Set to `json` for structured log output                                | —                       |

### CLI Client

| Variable        | Purpose                               | Default                 |
| --------------- | ------------------------------------- | ----------------------- |
| `BREWLOG_URL`   | Server URL                            | `http://localhost:3000` |
| `BREWLOG_TOKEN` | API bearer token for write operations | —                       |

### Integrations

| Variable                     | Purpose                                                                     | Default       |
| ----------------------------- | ---------------------------------------------------------------------------- | ------------- |
| `BREWLOG_INFERENCE_PROVIDER`  | AI inference backend: `openrouter` or `openai-compatible`                    | `openrouter`  |
| `BREWLOG_FOURSQUARE_API_KEY`  | [Foursquare](https://foursquare.com/) Places API key for nearby cafe search  | —             |

Foursquare is optional. When `BREWLOG_FOURSQUARE_API_KEY` is unset or blank, the server starts
normally and nearby cafe search is disabled. Search requests return a validation error explaining
how to enable the integration.

#### `openrouter` provider (default)

A preset for [OpenRouter](https://openrouter.ai/)'s own API — same endpoint, same env vars as
before, plus the `openrouter:web_search` server tool on every extraction request.

| Variable                     | Purpose                          | Default            |
| ----------------------------- | --------------------------------- | ------------------ |
| `BREWLOG_OPENROUTER_API_KEY` | OpenRouter API key                | **required**       |
| `BREWLOG_OPENROUTER_MODEL`   | LLM model for AI extraction       | `openrouter/free`  |

#### `openai-compatible` provider

Routes AI extraction through any OpenAI Chat Completions-compatible endpoint (e.g. an in-cluster
LiteLLM proxy) instead of OpenRouter. Sends no server-side tools.

| Variable                      | Purpose                                                                              | Default                                    |
| ------------------------------ | -------------------------------------------------------------------------------------- | ------------------------------------------- |
| `BREWLOG_INFERENCE_BASE_URL`  | Chat-completions endpoint                                                            | **required**                                |
| `BREWLOG_INFERENCE_API_KEY`   | API key, sent as a bearer token. Omitted when unset (e.g. the proxy injects its own)  | —                                            |
| `BREWLOG_INFERENCE_MODEL`     | LLM model. Omitted from the request when unset, so the proxy picks its own default   | —                                            |

## Development Setup

Brewlog uses [Canonical Workshop](https://github.com/canonical/workshop) for local
development and CI. On a host with [LXD configured](https://ubuntu.com/workshop/docs/tutorial/part-1-get-started/#tut-install),
install Workshop and launch the environment from the repository root.

```bash
sudo snap install workshop --classic
workshop launch
workshop run -- check
```

Use `workshop refresh` after pulling changes to the Workshop definition or SDKs.
The environment uses the stable Rust SDK and provides Node.js, prek, Codex, Tailwind
CSS, and flyctl.

## Contributing

```bash
workshop run -- fmt
workshop run -- pre-commit
workshop run -- build
workshop run -- test
workshop run -- codex
```

The `codex` action runs `codex --yolo` inside the workshop. Use `workshop shell`
to run Cargo commands directly. For new SQL migrations, install the SQLx CLI
inside the workshop and use `sqlx migrate add <name>`.

Browser tests use matching Chrome for Testing and ChromeDriver builds on Linux
amd64. Install them once per workshop and run the E2E suite.

```bash
workshop run -- install-e2e
workshop run -- test-e2e
```

Both actions use `$HOME/.cache/brewlog/chrome-for-testing` by default. To use
another directory, forward `CHROME_FOR_TESTING_DIR` to both actions with
`workshop run --env CHROME_FOR_TESTING_DIR -- <action>`.

GitHub Actions runs the same check and browser test actions on pull requests.
For deployment, it publishes the Docker image to GHCR and passes its tag to
the Workshop `deploy` action with the Fly.io token.

See [AGENTS.md](AGENTS.md) for architecture, code patterns, and development conventions.

## License

[Apache License 2.0](LICENSE)
