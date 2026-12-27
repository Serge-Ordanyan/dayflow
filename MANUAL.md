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
