# Lea

A small desktop cat for Windows. Rust, plain Win32, no dependencies.
She is based on a real cat: [why she exists](MOTIVATION.md).

    cargo run --release

The program ends up at `target/release/lea.exe`. Copy it wherever you like.

- **Click her:** slow blink
- **Drag her:** pick her up and drop her
- **Right-click her, or her tray icon:** nap, donut, size, quit
- **Start with Windows:** press Win+R, open `shell:startup`, put a shortcut to `lea.exe` there

She walks, sits, grooms, loafs, hops onto the active window and falls asleep after a minute
without input. She hides when an app covers the whole screen. From 15 October to 1 November
she wears her cape.

She reads the cursor position, the active window's edges and the time since your last input.
She can't see what you type, writes no files and never goes online.

`src/main.rs` is the cat, `src/win.rs` is Windows, `lea.bin` is the art.
To change her habits, start with `decide()` in `main.rs`.
