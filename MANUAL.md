# Dayflow Manual

A daily planner with Armenian tasks on the left and English on the right.

## Using the app
- Add a task: type it in a column and press Enter or "+ Add".
- Armenian tasks are translated to English automatically.
- Edit a task: click its text, change it, then press Enter or click elsewhere.
- Complete a task: tick its checkbox.
- Delete a task: click ×. Deleting an Armenian task also deletes its translation.
- "Clear completed" removes finished tasks.
- "Reset today's list": click twice to delete everything.

## Good to know
- Tasks are saved locally on this computer.
- Translation needs internet and sends the Armenian text to MyMemory.
- Free translation has a daily limit, and results may need correcting.

## Build from source
Requires Xcode Command Line Tools, Rust and Node.js.

    npm install
    npm run dev
    npm run build

The app is created in `src-tauri/target/release/bundle/macos/`.

## Install on any Mac

Each Mac builds its own copy, so this works on both Apple Silicon and Intel
(if its macOS is recent enough for these tools).

### 1. Install the tools (once per Mac)

    xcode-select --install
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

Install Node.js LTS from https://nodejs.org and GitHub CLI from
https://cli.github.com, then reopen Terminal and sign in:

    gh auth login

### 2. Download, build and install

    cd ~/Downloads
    gh repo clone dayflow
    cd dayflow
    npm install
    npm run build
    ditto src-tauri/target/release/bundle/macos/Dayflow.app /Applications/Dayflow.app
    open /Applications/Dayflow.app

### Update later

Quit Dayflow, then run:

    cd ~/Downloads/dayflow
    git pull
    npm install
    npm run build
    ditto src-tauri/target/release/bundle/macos/Dayflow.app /Applications/Dayflow.app

Tasks are stored separately on each Mac and do not sync.

## Themes and languages
- ☾ / ☀ switches dark and light mode.
- The top menu changes the app language (Armenian, English, Russian).
- Each column heading is a menu for that column's language.

The code is in `src/`: index.html, styles.css, i18n.js, translate.js, app.js.

## Themes and languages
- ☾ / ☀ switches dark and light mode.
- The top menu changes the app language (Armenian, English, Russian).
- Each column heading is a menu for that column's language.

The code is in `src/`: index.html, styles.css, i18n.js, translate.js, app.js.
