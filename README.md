# sidterm

A terminal portfolio written in Rust and compiled directly to WebAssembly (`wasm32-unknown-unknown`) — zero Cargo dependencies, no JS framework, no bundler.

All shell state, command dispatch, virtual filesystem logic, markup escaping, tab completion, history, and animations live in Rust (`app.wasm`). [`web/index.html`](web/index.html) is a self-contained stylesheet and lightweight ES-module bridge that forwards browser events in and applies DOM updates out.

## Features

- **Boot-gated shell (`sidsh`)** — opens on the `sidsrlal` banner and locks commands and completions behind `init` (or `reboot`), which runs a staged `sid-os` boot sequence (kernel log lines, `[      ]` → `[  OK  ]` service checks, and a variable-speed `1–100%` progress bar).
- **Non-blocking animations** — boot output and chat streaming (`16` chars every `28ms`) are scheduled via `requestAnimationFrame` / `setTimeout`. Any keypress or pointer click flushes the queue immediately; `prefers-reduced-motion: reduce` skips animations automatically.
- **Dual navigation** — explore via portfolio commands (`projects`, `open 1`, `about`) or POSIX-style filesystem commands (`cd projects`, `ls`, `cat redteam`) over a read-only `/home/guest` tree (`~`, `.`, `..`, relative and absolute paths).
- **Shell ergonomics** — `Tab` completion (commands, `open` slugs, `cd` directories, `ls`/`cat` paths), `Up`/`Down` history with draft preservation, `Ctrl+L` screen clear, `Ctrl+C` line cancel, and edit-distance typo hints (`Did you mean '...'?`).
- **Safe HTML rendering** — visitor input and dynamic text are escaped before hitting the DOM, and inline `{link:URL|label}` tags only accept `https://` and `mailto:` URLs.
- **Mobile-friendly terminal** — no on-screen buttons or nav chips; tap anywhere to focus input, with tables sized to fit a `42`-column mobile viewport.
- **Chat mode** — interactive `chat` session with built-in scripted replies by default, or optional Phase 2 integration against any HTTP JSON endpoint (`CHAT_ENDPOINT`).

## Commands

Run `init` first to boot the shell.

| Command | Aliases | Description |
| :--- | :--- | :--- |
| `init` | `reboot` | Run the boot sequence and unlock the shell |
| `help` | `?`, `commands` | List available commands |
| `about` | — | Bio and background |
| `projects` | — | List all 7 projects |
| `open <n>` | — | Inspect a project by index, slug, or prefix |
| `skills` | — | Languages, frontend, tools, and focus |
| `contact` | `links`, `email` | Email and social links |
| `ls [dir]` | — | List directory contents |
| `cd <dir>` | — | Change working directory |
| `cat <file>` | — | Print a file (`about.txt`, `projects/<slug>`, etc.) |
| `chat` | — | Enter interactive chat (`/exit` or `quit` to leave) |
| `clear` | `cls` | Clear terminal output |

Additional shell utilities: `banner`, `whoami`, `pwd`, `uname`, `date`, `echo`, `sudo`, `rm`, `exit` (`logout`).

## Quick Start

### Prerequisites

- Rust toolchain (`cargo`, `rustc`)
- `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
```

### Build

```sh
./build.sh
```

`build.sh` compiles the release Wasm binary (`opt-level = "s"`, `lto = true`, `panic = "abort"`, `strip = true`) and outputs `dist/app.wasm` alongside `dist/index.html` and `dist/favicon.svg`. If [Binaryen](https://github.com/WebAssembly/binaryen) is installed, you can optionally shrink it further with `wasm-opt -Oz dist/app.wasm -o dist/app.wasm`.

On Windows PowerShell without a POSIX shell:

```powershell
cargo build --release --target wasm32-unknown-unknown
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\wasm32-unknown-unknown\release\sidterm.wasm dist\app.wasm
Copy-Item web\index.html dist\index.html
Copy-Item web\favicon.svg dist\favicon.svg
```

### Serve Locally

Serve `dist/` over HTTP — opening `dist/index.html` via `file://` will fail because browsers block `fetch('app.wasm')` from local disk:

```sh
python3 -m http.server -d dist 8080
```

## Architecture

```text
src/
├── content.rs    Site copy, banner, skills, contacts, projects, CHAT_ENDPOINT
├── commands.rs   Command registry, boot sequence, dispatch, typo matching, ls/cd/cat
├── term.rs       Terminal state, UTF-16 caret tracking, history, chat flow, job queue
├── fs.rs         Read-only /home/guest virtual filesystem and path completion
├── fmt.rs        Inline markup parser, HTML escaping, URL allowlist, JSON escaping
├── chat.rs       Local scripted fallback replies when CHAT_ENDPOINT is empty
├── host.rs       Wasm env FFI imports (wasm32) and native Fake DOM (tests)
└── lib.rs        C ABI exports (alloc, dealloc, start, on_input, on_key, flush, tick, on_chat_reply)
web/
├── favicon.svg   Minimalist red terminal prompt SVG favicon
└── index.html    Black/red terminal CSS, <noscript> fallback, and ES module Wasm bridge
tests/
└── app.rs        30 integration tests running natively against host::Fake
build.sh          Release build script generating dist/
```

### Rust ↔ Browser Boundary

Instead of `wasm-bindgen`, `src/lib.rs` exposes a minimal C ABI (`alloc`, `dealloc`, `start`, `on_input`, `on_key`, `flush`, `tick`, `on_chat_reply`) and imports 11 DOM/timer callbacks from `env` (`h_row`, `h_set_row`, `h_rm_row`, `h_clear`, `h_line`, `h_line_visible`, `h_input`, `h_focus`, `h_frame`, `h_chat`, `h_date`).

When built natively for tests (`#[cfg(not(target_arch = "wasm32"))]`), `src/host.rs` swaps those FFI imports for an in-memory `Fake` DOM so the full terminal, animation queue, and exported ABI can be tested directly with `cargo test`.

## Customization

Edit [`src/content.rs`](src/content.rs) to update personal info, `ABOUT`, `SKILLS`, `CONTACT`, `PROJECTS`, or `CHAT_ENDPOINT`.

- **Inline markup:** `{red}..{/}`, `{white}..{/}`, `{dim}..{/}`, `{bold}..{/}`, `{amber}..{/}`, and `{link:https://example.com|label}` (or `mailto:...`).
- **Projects:** Empty fields (`status`, `stack`, `summary`, `points`, `demo`) are omitted automatically when printed. Keep `Project.short` within `24` characters so `projects` rows stay within the `42`-column mobile layout.
- **Styling:** Colors, typography, and cursor behavior live in the `<style>` block of [`web/index.html`](web/index.html).

### Remote Chat Backend (Phase 2)

Set `CHAT_ENDPOINT` in [`src/content.rs`](src/content.rs) to your proxy endpoint URL. The frontend sends a `POST` request with `Content-Type: application/json` containing up to the last 20 conversation turns:

```json
{
  "messages": [
    { "role": "user", "content": "..." },
    { "role": "assistant", "content": "..." }
  ]
}
```

And expects a JSON response in the form:

```json
{ "reply": "..." }
```

Put your model API key on a serverless proxy behind `CHAT_ENDPOINT` — never embed secrets in client-side code.

## Tests

```sh
cargo test
```

Runs all 30 integration tests in [`tests/app.rs`](tests/app.rs) natively against `host::Fake`, verifying:

- Boot gating before `init`, staged boot output, frame/duration bounds (`<= 85` ticks, `4800–9500ms`), `flush()` equivalence, and `prefers-reduced-motion`
- HTML/XSS sanitization across all commands and `{link:...}` URL protocol filtering
- UTF-16 caret offset conversion, block cursor rendering, `Ctrl+C` / `Ctrl+L`, history + draft preservation
- Tab completion for commands, project slugs, and directory/file paths
- Shell navigation and error messages matching POSIX expectations
- `42`-column mobile width limits, `59`-column banner bounds, absence of UI chip buttons, and Wasm ABI round-trip calls
