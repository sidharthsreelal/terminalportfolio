# sidterm

Portfolio site as a terminal, written in Rust and compiled to WebAssembly.
No crates, no JS framework, no build tooling besides cargo.

## Build

```sh
rustup target add wasm32-unknown-unknown   # once
./build.sh                                 # writes dist/index.html and dist/app.wasm
```

Serve `dist/` from any static host. Opening `index.html` from `file://` will not work because browsers
refuse to fetch `.wasm` from disk; use `python3 -m http.server -d dist`.

## Edit

All text, projects and links are in `src/content.rs`. Look and layout are in the `<style>` block of
`web/index.html`. Markup in strings: `{red}..{/}`, `{white}..{/}`, `{dim}..{/}`, `{bold}..{/}`,
`{amber}..{/}`, `{link:https://example.com|label}`.

Open items in `content.rs`: the `about` text, and details for every project except backlight.
Empty project fields are skipped when printed.

## Navigating

Everything is reachable two ways, like a real machine:

```
guest@sid:~$ projects            guest@sid:~$ cd projects
guest@sid:~$ open 2              guest@sid:~/projects$ ls
guest@sid:~$ about               guest@sid:~/projects$ cat backlight
```

The file tree is `~/{about.txt, skills.txt, contact.txt, projects/}` and `~/projects/<name>`
(`src/fs.rs`). `ls`, `cd`, `cat`, `pwd` accept relative paths, `..`, `~`, `/home/guest/...` and
print the same errors a shell does. Tab completes commands, project names and paths. Up/down
recall history, ctrl+l clears, ctrl+c cancels the line. There are no on-screen buttons; on a phone,
tap anywhere to bring up the keyboard.

## How it works

```
src/content.rs    data
src/commands.rs   command table, dispatch, completion, fake-shell commands
src/term.rs       terminal state: input line, history, modes, animation queue
src/chat.rs       scripted chat replies
src/fs.rs         the file tree behind ls / cd / cat
src/fmt.rs        markup -> escaped HTML (all visitor text goes through esc())
src/host.rs       the browser calls the crate needs; a fake DOM when built natively
src/lib.rs        exported functions the page calls
web/index.html    CSS plus a ~90 line shim that forwards events in and applies DOM changes out
```

Nothing waits. Output is either instant or queued and played at two lines per frame, so `init`
takes about 11 frames (under 200 ms) and a chat reply about 6. Any key press or tap finishes the
animation immediately and then runs, so input is never blocked. Users with reduced-motion set get
everything at once.

## Tests

```sh
cargo test
```

Runs the whole app against the fake DOM in `host.rs`: commands, escaping, history, completion,
boot speed (asserts at most 12 frames), flush behaviour, navigation and path completion, chat,
phone column widths, and the exported ABI.

## Chat model (phase 2)

Set `CHAT_ENDPOINT` in `content.rs`. The page POSTs

```
{"messages":[{"role":"user","content":"..."}, ...]}     last 20 turns
```

and expects `{"reply":"..."}`. Keep the Mistral key on a serverless function in between, not in the page.
