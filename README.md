# Discord Minimal

A business-focused macOS desktop client for [Discord](https://discord.com/app). Built with **Tauri 2**, it wraps the official web app in a lightweight shell and injects CSS/JS to strip gamer-oriented clutter, tighten the layout, and add native controls you cannot get from the stock Electron client.

**Bundle ID:** `com.remondevries.discord-minimal` · **Linear:** [Discord UI enhancement](https://linear.app/lemodesign/project/discord-ui-enhancement-4367669aa1d1)

## Why this exists

- **Business-first UI** — hide Nitro promos, Events, Server Boosts, and Download Apps noise
- **More control** — toggle Clean UI, custom chrome, and global hotkeys
- **Lighter shell** — Tauri webview instead of the full Discord Electron app

## Tech stack

| Layer | Stack |
|-------|-------|
| Shell | Tauri 2 (Rust) |
| UI | Discord web app in embedded webview |
| Customization | Injected CSS/JS in `src-tauri/resources/inject/` |
| Tooling | npm, `@tauri-apps/cli`, Cargo |

## Requirements

- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/) (for the Tauri CLI)
- macOS: Xcode Command Line Tools

## Development

```bash
npm install
npm run tauri dev
```

## Production build

```bash
npm run tauri build
```

Output: `src-tauri/target/release/bundle/macos/Discord Minimal.app`

## Hotkeys

Edit [`src-tauri/hotkeys.json`](src-tauri/hotkeys.json):

| Action | Default shortcut | Description |
|--------|------------------|-------------|
| `toggle_window` | Cmd+Shift+D | Show/hide the app window |
| `toggle_minimal_ui` | Cmd+Shift+M | Toggle Clean UI mode |
| `toggle_member_list` | Cmd+Shift+L | Toggle Discord member list |
| `focus_quick_switcher` | Cmd+K | Open Discord quick switcher |
| `reload_discord` | Cmd+Shift+R | Reload Discord web client |
| `toggle_devtools` | Cmd+Option+I | Open/close Web Inspector |

## Clean UI

A minimal toggle sits in the guild column (above the user avatar). Flip it to hide promotional UI — Discord may re-render and strip classes; the bootstrap script re-applies them automatically.

Rules live in [`src-tauri/resources/inject/minimal.css`](src-tauri/resources/inject/minimal.css). Discord’s DOM changes over time — update selectors when elements reappear.

Console API:

```js
window.__discordMinimal.setMode('full')    // native Discord layout
window.__discordMinimal.setMode('minimal') // Clean UI
```

## Key paths

- `src-tauri/src/` — window, user agent, devtools, macOS title bar
- `src-tauri/resources/inject/` — bootstrap, Clean UI CSS, chrome layout
- `src-tauri/hotkeys.json` — global shortcuts
- `agent/` — Linear agent workflow config

## Notes

- Uses Discord’s official web app — log in with your normal account.
- Unofficial client; not affiliated with Discord.
- Voice uses WebRTC in the system webview. The app spoofs a Chrome user agent and requests microphone/camera permission on macOS.
- **Linux:** voice may fail — WebKitGTK often lacks full WebRTC support. macOS is the primary target.
