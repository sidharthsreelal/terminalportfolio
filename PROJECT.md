# sidterm
> Portfolio site as a terminal, written in Rust and compiled to WebAssembly.

**Stack:** Rust (`wasm32-unknown-unknown`), WebAssembly, HTML/CSS/Vanilla JS
**Repo:** https://github.com/sidharthsreelal/terminalportfolio

---

## State

### In Progress
Building the WebAssembly bundle (`dist/`) and hosting the site locally on a localhost port other than 3000.

### Next
1. Verify local static hosting of `dist/` on localhost (port other than 3000).
2. Rewrite `ABOUT` in `src/content.rs` in your own words.
3. Configure `CHAT_ENDPOINT` in `src/content.rs` for phase 2 chat API integration.

### Known Issues
- Port 3000 is already occupied on this machine, so local hosting must use another port.
- `src/content.rs` still has a TODO placeholder for `ABOUT`.

### Decisions
- [2026-11-26] Initialized `PROJECT.md` from repository baseline (`README.md`, `Cargo.toml`, `src/content.rs`).
- [2026-11-26] Host `dist/` using `python -m http.server` on an alternate port (not 3000) since Python 3.13 serves `.wasm` with `application/wasm`.
- [2026-11-26] Switched `web/index.html` from centered `78ch` layout to flush-left full-width terminal alignment with tighter monospace spacing (`14px / 1.28`, ligatures disabled), and removed extra outer blank rows in `src/commands.rs` and `src/term.rs` while keeping the black/red/white/dim palette.
- [2026-11-26] Upgraded `init` (`boot`) in `src/commands.rs`, `src/term.rs`, and `web/index.html` to a phased kernel/dmesg + `[  OK  ]` service startup sequence, styled progress bar (`{red}`/`{dim}`/`{white}`), `/home/guest` path consistency, and ~38ms frame pacing in `h_frame` (still instantly flushable).
- [2026-11-26] Populated `short` descriptions (<=24 chars) and full GitHub-sourced details (`status`, `summary`, `stack`, `points`, `links`) in `src/content.rs` for `redteam`, `plinth`, `imprint`, `threatdeskos`, `passcli`, and `vaultpad`.
- [2026-11-26] Replaced generic `Project.links` (`link` label) with explicit `github` and optional `demo` fields in `src/content.rs` and `show_project` (`src/commands.rs`), rendering `github` before `demo` and omitting `demo` when empty.
- [2026-11-26] Audited actual source code across all 7 GitHub repositories (ignoring READMEs) and rewrote `short`, `summary`, `stack`, and `points` in `src/content.rs` from verified code behavior.
- [2026-11-26] Replaced fixed-cadence `init` with variable `h_frame(ms)` delays, live `[ * ]` -> `[ OK ]` `Job::Spin` units in `src/term.rs`, screen clear + kernel dmesg burst + sweeping `banner` handoff in `src/commands.rs` (~2.7-3s total, instantly flushable).
- [2026-11-26] Updated `init` per user spec to ~5s multi-phase boot: print all 6 service rows with empty `[      ]` brackets, fill `[  OK  ]` sequentially via `Job::Slot` + `Job::MarkOk`, then animate a non-uniform `1-100%` loading bar (`build_progress_steps`) before session ready and banner sweep.
- [2026-11-26] Slowed `init` pacing across all phases (~8.5-9.5s total) so empty `[      ]` slots, sequential `[  OK  ]` transitions, and irregular `1-100%` progress stalls/bursts are clearly readable.
- [2026-11-27] Stopped `init` from re-printing the `sidsrlal` banner at the end; boot now finishes cleanly at `session guest@sid ready.` and returns to the prompt.
- [2026-11-27] Removed `t.clear()` from `boot()` (`src/commands.rs`) so the initial `sidsrlal` banner, tagline, and hint remain in place above `init`.
- [2026-11-27] Tightened `[  OK  ]` slot transition timing in `boot()` (`src/commands.rs`) to 160-290ms per item.
- [2026-11-27] Gated all commands, Tab completions (except `init`/`reboot`), and hash deep links behind `Term.booted` (`src/commands.rs`, `src/term.rs`) so nothing runs until the user runs `init`.
- [2026-11-27] Updated initial banner hint to `Type init to boot.` (and `Tap anywhere to type. Type init to boot.` on touch) before boot, and moved `type help for commands.` to the end of `boot()`.
- [2026-11-27] Initialized git history in 11 commits and configured remote repository `sidharthsreelal/terminalportfolio`.
- [2026-11-27] Added `vercel.json` (`framework: null`, `rustup` bootstrap + `sh build.sh`, `outputDirectory: "dist"`, `application/wasm` + `must-revalidate` headers) and `.gitattributes` (`*.sh text eol=lf`) with LF line endings on `build.sh` for reliable Vercel builds.
- [2026-11-28] Moved the `rustup`/target bootstrap from `vercel.json` into `build.sh` so `vercel.json`'s `buildCommand` (`sh build.sh`, 11 chars) stays under Vercel's 256-character limit.
- [2026-11-28] Added a minimalist `#ff2d2d` `>_` SVG favicon at `web/favicon.svg`, linked it in `web/index.html`, and included it in `build.sh` output to `dist/`.

---

## Log
<!-- Newest entries at the top. Never edit old entries. -->
