# Discord Minimal (backsteros-discord)

Tauri 2 desktop wrapper around Discord web (`https://discord.com/app`). Product name: **Discord Minimal**. Identifier: `com.remondevries.discord-minimal`.

UI customization lives in `src-tauri/resources/inject/` (CSS/JS injected into the Discord webview). Native shell and permissions: `src-tauri/src/`.

## Dev & build

```bash
npm run tauri dev
npm run tauri build
```

Production bundle (macOS): `src-tauri/target/release/bundle/macos/Discord Minimal.app`

## Linear issue descriptions

When creating or updating Linear issues (MCP or API), the **description** opens with **summary prose** in plain paragraphs. **Never** start with `## Summary` or any markdown heading — the issue title is already the heading.

Progress, PR links, and resolutions belong in **comments**, not the description.

Full template and rules: **`linear-workflow`** skill · Verification: [`agent/linear/verification.md`](agent/linear/verification.md) · Config: [`agent/project.config.json`](agent/project.config.json) · Hard stops: [`.cursor/rules/agent.mdc`](.cursor/rules/agent.mdc).
