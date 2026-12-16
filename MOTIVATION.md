# Why Lea exists

Lea is a real cat. I love her, I miss her, and I can't visit her anymore.

One night I was missing her and remembered the little pets that used to live on old
Windows desktops. So now she lives on mine.

The real Lea liked to interrupt me while I was working. The first day I had this running,
she walked across the screen, right over the sentence I was typing. It felt like she was here.

That is what this project is for: not a collection of characters, but *your* pet, with the
habits only you remember.

## Why it is native

A cat that sits on your screen all day should cost almost nothing. So there is no React, no
Electron, no Tauri and no browser hiding inside. She is plain Rust talking directly to Windows,
with zero dependencies.

Measured on my machine, on Windows, over 40 seconds with Lea at 288x288 pixels:

| | |
|---|---|
| Program size | 312 KB |
| Private memory | 2.6 MB |
| CPU | about 0.6% of one core |
| Threads | 1 |

## Built with AI

I built Lea together with Claude. AI makes it easy to reach for a big framework and end up
with a lot of code. I wanted to see it go the other way: small, native, and readable from
start to finish.

## What that means for the code

- **Habits come from the real animal.** Lea's are never made up to fill a gap.
- **She stays small.** Every dependency and every megabyte has to earn its place.
- **She respects you.** No network, no files written, and she never sees what you type.
- **She is the example, not the limit.** The goal is for anyone to bring their own pet.
