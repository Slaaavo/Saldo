# Saldo's rules for slavo-mode-mini

The user-level `slavo-mode-mini` skill and its `worker.md` read this file. It wins over both. The trunk is `master`, and the remote is `origin` on GitHub.

## Real database

`verify-saldo` never opens the real database. It runs the app as `com.teamsumbal.saldo.dev`, whose `saldo.db` lives in `~/Library/Application Support/com.teamsumbal.saldo.dev/` and is disposable. Use it for every check. Inside it, pick the dev DB or demo mode per that skill.

Plain `pnpm tauri dev` is different. It keeps the installed app's identifier, so it opens the same `saldo.db` as the installed Saldo app on this Mac. That file is in `~/Library/Application Support/com.teamsumbal.saldo/`, or in the folder that `db-location.json` there names. The app runs pending migrations on it at startup, before demo mode is available, and fetches missing FX rates into it when an OXR key is saved. `saldo mcp` from a plain `cargo build` opens the real database too.

- Run plain `pnpm tauri dev` only when the user asks for a run on real data. An agent never runs it.
- Before such a run on a branch that adds a file to `migrations/`, back up the database. While no Saldo instance runs, copy `saldo.db`, `saldo.db-wal`, and `saldo.db-shm` to the same folder with a `.bak-<YYYYMMDD-HHMMSS>` suffix. If the user's own Saldo app is open, ask them to close it. Name the backup path in your reply.

## Worktree setup

- Run `pnpm install --frozen-lockfile` with the Bash sandbox disabled, because pnpm 12 rejects the sandbox proxy's TLS certificate. Never use npm or yarn.
- Copy `src-tauri/libpdfium.dylib` from the main checkout. Git ignores it, the macOS Tauri config bundles it, and eKasa receipt import loads it at runtime.
- Only one `tauri dev` can run on this machine, because Vite holds port 1420 with `strictPort`. That includes `verify-saldo` runs. If the port is taken, another session is running the app. Wait and retry.

## Checks

- The verification skill is `verify-saldo` (`.claude/skills/verify-saldo/`). Unit tests and the Playwright specs in `tests/` do not replace it. The specs drive `localhost:1420` in a plain browser, which has no Tauri IPC.
- The full check is `pnpm run ci`. Bare `pnpm ci` is pnpm's clean install and wipes `node_modules`.
- An agent proves a finding with `cargo test`, `pnpm test`, or a script on a temporary database.

## Commits

- The husky pre-commit hook runs `lint-staged`, then `cargo fmt` and `cargo clippy -- -D warnings` in `src-tauri/`. Run `cargo fmt` there before you stage. The hook's `cargo fmt` rewrites files after staging, so its fixes stay out of the commit.

## What to write down

- The decision log is `memory.md`. Append each business-logic answer per `.agents/skills/remember/SKILL.md`, and skip that procedure's confirmation step, because the answer already came from the user. Git ignores `memory.md`, so it exists only in the main checkout.
- Propose new conventions for `implementation-rules.md` per the same skill, which asks the user before it writes.
- When behavior changes, the feature map in `.claude/skills/verify-saldo/features/` changes with it.
