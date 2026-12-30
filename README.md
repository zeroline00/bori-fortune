# Bori Fortune

[한국어](README.ko.md)

A hamster developer who sits on your desktop, reads your **developer fortune** for the day, and tells you when your AI agent needs you.

![Bori giving a fortune, waiting for approval, and celebrating](docs/hero.png)

Bori is from the Instagram comic [@zeroline.toon](https://www.instagram.com/zeroline.toon/).

## What Bori does

- **Today's fortune.** One line, why (from the Korean four-pillar calendar), and one small thing to do. Same answer all day. A birthday is optional and never leaves your computer. It is for fun.
- **Watches Claude Code.** Types while it works, hops when it is waiting for your approval, jumps when it is done.
- **Answers questions.** Through your own Claude Code login, or a local model in Ollama.
- **Wears your avatar.** Drop one PNG, JPG, GIF or WebP on Bori and it moves like Bori does.

Bori stays where you put it: it moves in place and never wanders over your work.

## Install

Download from the [latest release](https://github.com/zeroline00/bori-fortune/releases/latest): `.dmg` for macOS, `-setup.exe` for Windows.

The builds are **not code-signed**, so your system will warn you the first time.

- macOS: drag the app to Applications and open it once. Then go to System Settings → Privacy & Security and choose **Open Anyway**.
- Windows: on the SmartScreen dialog choose **More info → Run anyway**.

Click Bori for the fortune. The menu bar (tray) icon has size, language, avatar and settings.

## Connecting Claude Code

Settings → *Claude Code status* shows exactly what will be added to your `settings.json`, keeps a backup, and leaves your other hooks alone. Approval reminders arrive about six seconds late, because that is when Claude Code sends them. **Disconnect before deleting the app.**

If you use another config folder (`CLAUDE_CONFIG_DIR`), put it in the folder box.

## Privacy and safety

| | |
|---|---|
| Fortune and pet | No network. |
| Agent status | Stores session id, folder name, state and time. No conversation text. No server or open port. |
| Ask, with Claude | Your question goes to Anthropic and uses your plan. Claude is started with **no tools**: it cannot read or change files or run commands. |
| Ask, with Ollama | Stays on your computer (`127.0.0.1:11434`). |

Conversation is kept in memory only and forgotten when you quit.

## Build

Needs Rust and Node 22+.

```sh
npm install
npm test && (cd src-tauri && cargo test)
npm run build
```

## Known limits

- Windows builds are tested in CI only, not on a physical PC yet. Reports are welcome.
- No Linux build, no voice, and Bori cannot run tasks for you.

## License

Code: [MIT](LICENSE). The Bori pictures are **not** MIT: see [ASSETS-LICENSE.md](ASSETS-LICENSE.md).
