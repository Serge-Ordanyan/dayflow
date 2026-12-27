# Dayflow (Tauri, macOS)

Install once:
1. `xcode-select --install`
2. Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` (then reopen Terminal)
3. Node.js LTS from https://nodejs.org

Run, inside this folder:

    npm install
    npm run dev      # test window
    npm run build    # real app

The app appears in `src-tauri/target/release/bundle/macos/Dayflow.app`. Drag it to Applications.

Auto-translation needs internet (MyMemory service).
