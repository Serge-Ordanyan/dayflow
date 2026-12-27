# Dayflow Manual

A daily planner with automatic translation, written in Rust (Leptos + Tauri).

## Using the app
- Type a task and press Enter or "+ Add". Left column tasks are translated to the right column.
- Click a task's text to edit it. Tick to complete, × to delete.
- "Clear completed" removes finished tasks. Click reset twice to delete everything.
- The top menu changes the app language. Each column heading sets that column's language.
- ☾ / ☀ switches dark and light mode.
- Tasks are saved on each Mac and do not sync. Translation needs internet and uses MyMemory.

## Install on any Mac

### 1. Tools (once per Mac)

    xcode-select --install
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

Reopen Terminal, then:

    rustup target add wasm32-unknown-unknown
    cargo install trunk --locked
    cargo install tauri-cli --version '^2' --locked

Install GitHub CLI from https://cli.github.com and run `gh auth login`.

### 2. Build and install

    cd ~/Downloads
    gh repo clone dayflow
    cd dayflow
    (cd ui && trunk build --release) && cargo tauri build
    rm -rf /Applications/Dayflow.app
    ditto src-tauri/target/release/bundle/macos/Dayflow.app /Applications/Dayflow.app
    open /Applications/Dayflow.app

### Update later

    cd ~/Downloads/dayflow
    git pull

Then repeat the last four commands of step 2.

## Code
- `ui/src/`: main.rs (screen and actions), model.rs (tasks), i18n.rs (languages), translate.rs
- `ui/styles.css`: design
- `src-tauri/`: macOS app shell
