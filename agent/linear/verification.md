# Linear verification — Discord Minimal (backsteros-discord)

Project-specific checks for PR handoff and issue **Verification** sections. Global Linear rules: **`linear-workflow`** skill (`~/.cursor/skills/linear-workflow/`).

## Build

- [ ] `npm run tauri build` (release build succeeds)

## Local checks

- [ ] `npm run tauri dev` — app launches and Discord loads
- [ ] Clean UI toggle — enable/disable; hidden elements stay hidden after Discord re-renders
- [ ] Title bar / guild ribbon layout (macOS overlay traffic lights)
- [ ] Voice channel join (user agent + mic permission — not a CI check)
- [ ] Global hotkeys if `src-tauri/hotkeys.json` changed (`Cmd+Option+I` devtools, etc.)

## Scope hints

| Change | Label | Check |
|--------|-------|-------|
| `agent/**`, docs | `cloud` | build only |
| `src-tauri/resources/inject/**` | `review` | dev + visual pass |
| `src-tauri/src/**`, `Info.plist`, `Cargo.toml` | `review` or `local` | dev + native behavior |

Cloud agents hand off before runtime-only rows.
