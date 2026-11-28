# Phone copy

Saldo writes one complete file, `Phone/saldo-phone.db`, next to the database a few seconds after every change, so a folder sync can carry it to the phone app. Settings → Data Storage shows the copy's path and when it was last written. Writes in demo mode never reach it, and `saldo mcp` writes it after a recorded or undone batch even while the app is closed.

## Sub-features

- `pc-start` writes the copy when the app starts.
- `pc-change` rewrites the copy about 2 s after the last change made in the window.
- `pc-quit` writes the copy when the app quits less than 2 s after a change.
- `pc-settings` shows the copy's path and "Written <day> at <time>" in Settings, or why it could not be written.
- `pc-demo` leaves the copy alone while demo mode changes data.
- `pc-mcp` rewrites the copy after a committed `record_batch` or `undo_batch`, with the app closed.

## How to get to it (user POV)

- Sidebar → `Settings` → `Data Storage` → `Copy for the phone`.
- Any change in the app, such as a bucket's on/off switch on the dashboard.
- Claude recording a batch through `saldo mcp`.

## Driving it with computer use

Preconditions:

- Baseline from the [README](./README.md), on the dev DB. The copy is `~/Library/Application Support/com.teamsumbal.saldo.dev/Phone/saldo-phone.db`. Read it with `sqlite3 -readonly` (sandbox off), because `evidence.sh db` reads only the dev DB, and paste the output into an `evidence.sh note`.

- **Start (`pc-start`).** Right after `wait-ready.sh`, `Phone/` holds only `saldo-phone.db`. `select value from app_setting where key = 'phone_copy_written_at'` on the copy gives the launch time, `pragma journal_mode` gives `delete`, and the copy has no `oxr_app_id` row.
- **Settings (`pc-settings`).** `AXLink "Settings"`, scroll down 10. Under `Data Storage` the label `Copy for the phone` shows the copy's path and `Written 28 November 2026 at 14:04`. The line refreshes every 5 s while Settings is open.
- **Change (`pc-change`).** On the Dashboard, click a bucket's switch (`AXCheckBox/AXSwitch "Count <bucket> in Left to Spend"`). The card shows `Off`. About 5 s later the copy's `account.bucket_enabled` for that bucket is 0 and `phone_copy_written_at` moved. Click the switch again to restore it.
- **Quit (`pc-quit`).** Grant computer use with `systemKeyCombos: true`. In one `app_batch`, click a bucket's switch and send `key` `cmd+q`. Saldo Dev quits the same second, and the copy's `phone_copy_written_at` is that second with the switch's new state. `app_menu` Quit comes about 2 s after the click, too late to tell the write on quit from the watcher's.
- **Demo (`pc-demo`).** `Settings` → `Start Demo Mode`, then switch a demo bucket off (Left to Spend changes). Wait 6 s: the copy's `phone_copy_written_at` did not move and it holds no demo account (`Emergency Fund`). Leave with `Exit Demo`.
- **MCP (`pc-mcp`).** Quit Saldo Dev with `app_menu`, then run `mcp.sh <nn>-mcp-record <steps.json>` with one `record` step (an expense invoice for person 1). The copy then holds the new event (`source_ref` `invoice:<issuer>/<number>`) and a new `phone_copy_written_at`. An `undo_batch` step rewrites it again with the event deleted. `mcp.sh` works after the quit and before `cleanup.sh`, because it needs the run's bundle.

## Gotchas

- Last driven end to end on 2026-11-28 in run `20261128-140423-feat-phone-copy`: `pc-start`, `pc-settings`, `pc-change`, `pc-demo` and `pc-mcp`. `pc-quit` was driven in run `20261128-181633-feat-phone-copy`.
- The change step uses a bucket switch because background clicks inside a dialog close it on Darwin 27.2 (see [bank checks](./bank-checks.md)). Any change works, a dialog edit included, with full-screen control.
- A database move deletes the old folder's `Phone/` with the old database files, so a phone never keeps reading a copy that no longer changes.
