# Phone app on Android

The read-only Android app reads `saldo-phone.db` (the [phone copy](./phone-copy.md)) from the `Phone` folder chosen in Android's folder picker, keeps its own copy, and shows the live dashboard: Left to Spend big, the other totals on tap, then accounts with their check lines, buckets and assets, three of each with the rest on tap, and the person switch. A date field above the totals is the Mac's time machine: a picked day shows every number as of the end of that day. It keeps access to the folder, not the file, and finds the file in it by name. It checks the file on start, when it comes back to the screen, every 10 s while it is on screen and on Refresh, copies it only when its document id, modification time or size changed, and keeps the last good copy when a file cannot be used.

## Sub-features

- `pa-icon` shows the Saldo S on white, whole inside the launcher's round mask, under the name `Saldo`.
- `pa-empty` asks for the Phone folder before one was chosen.
- `pa-pick` opens the folder picker, adopts the folder's `saldo-phone.db` and shows the same numbers as the Mac.
- `pa-totals` folds the other totals under Left to Spend until tapped.
- `pa-rows` shows three rows per group and the rest after `Show all N`.
- `pa-person` switches every number to one person.
- `pa-time-machine` shows every number as of the end of a picked day under an amber note that stays at the top while the page scrolls. The day stays when the user leaves the app and when a newer file arrives, until `Back to live` or the `×`. A fresh start is live.
- `pa-refresh` reads a newer synced file on Refresh and on start.
- `pa-replaced` keeps reading the folder after a sync deletes the file through Android's document system and writes a new one, as MEGA's sync does.
- `pa-watch` shows a newer file within 10 s while the app stays open, and copies nothing while the file is unchanged.
- `pa-unreadable` keeps the last good copy and says the file could not be read when a sync left it half-written, and reads it again by itself once it changes.
- `pa-missing` keeps the last good copy and says the folder has no `saldo-phone.db` while a sync replaces it or after a wrong folder was chosen, and reads it again by itself once it is back.
- `pa-restart` shows the kept copy after the app is stopped and opened again.
- `pa-upgrade` shows the kept copy with the no-access note after an update from the version that kept the picked file, until the folder is chosen.
- `pa-other` opens the folder picker from `Choose another folder` at the bottom of the dashboard.

## How to get to it (user POV)

- The Saldo app on the phone, after a MEGA sync of the Mac's `Phone` folder to the phone's storage.
- `Choose the Phone folder` on the first screen, then the picker's storage root (the device name), the synced folder, `USE THIS FOLDER` and `ALLOW`.
- The refresh icon next to `Data from <day>, <time>`.
- The date field under it, which reads `Live` until a day is picked.

## Driving it with computer use

Preconditions:

- The Android toolchain (see `CLAUDE.md` → Commands), an emulator `saldo_phone` (Pixel 7, `system-images;android-35;google_apis_playstore;arm64-v8a`) and `adb` at `~/Library/Android/sdk/platform-tools/adb`. Start the emulator with `~/Library/Android/sdk/emulator/emulator -avd saldo_phone -no-audio -no-boot-anim -no-snapshot-save` as a background task (sandbox off) and wait for `adb devices` to list `emulator-5554`. `adb` needs the sandbox off too, because it opens a local port.
- A built APK: `pnpm tauri android build --apk --debug --target aarch64` with the three environment variables, sandbox off. Install it with `adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.
- Copies from Saldo Dev: copy `~/Library/Application Support/com.teamsumbal.saldo.dev/Phone/saldo-phone.db` to the scratchpad and `adb push` it to `/sdcard/Download/Phone/saldo-phone.db`, which stands in for the MEGA folder. Make each later copy with `sqlite3` (a later `phone_copy_written_at` in `app_setting`, and a bucket's `bucket_enabled = 0` to move Left to Spend), and `touch` it right before the push. `adb push` keeps the Mac's modification time, and copies made in the same second with the same size look unchanged to the app.

Drive the emulator with `adb`, not computer use: `adb shell am start -n com.teamsumbal.saldo/.MainActivity` (the launcher's `monkey` refuses), `adb shell input tap <x> <y>` in device pixels (1080 × 2400), `adb shell uiautomator dump /sdcard/ui.xml` then `adb shell cat /sdcard/ui.xml` for element bounds, and `adb exec-out screencap -p > <file>.png` for screenshots, which the Read tool shows at 900 × 2000 (multiply by 1.2 for taps). Right after a start the dump can come back without the web view's nodes; dump again after a couple of seconds.

- **Icon (`pa-icon`).** `adb shell input keyevent KEYCODE_HOME`, then `adb shell input swipe 540 1900 540 600 300` opens the app drawer. The uiautomator dump has a node with `content-desc="Saldo"` and `text="Saldo"`. A screenshot cropped to its bounds shows the orange and blue S on a white circle, with both pointed tips inside the circle. Tauri's default icon is two yellow and teal rings.
- **Empty (`pa-empty`).** A fresh install (`adb shell pm clear com.teamsumbal.saldo`) shows `Open your Saldo copy` and the button `Choose the Phone folder`.
- **Pick (`pa-pick`).** Tap the button, then in the picker the breadcrumb or the menu's device root, `Download`, `Phone`, `USE THIS FOLDER` and `ALLOW`. The dashboard shows `Data from <the copy's stamp>` and the Left to Spend, accounts and check lines that Saldo Dev's dashboard shows for the same data. `adb shell run-as com.teamsumbal.saldo cat shared_prefs/phone_file.xml` holds `folder` = `content://com.android.externalstorage.documents/tree/primary%3ADownload%2FPhone`.
- **Totals (`pa-totals`).** Tap `Other totals`: the other headline totals list under Left to Spend with the Mac's values.
- **Rows (`pa-rows`).** With four or more accounts, three show and `Show all 4` adds the rest.
- **Person (`pa-person`).** Tap the switch and a person: every total and group follows.
- **Time machine (`pa-time-machine`).** The data needs entries on both sides of the day to pick. Note the Mac's numbers for that day first (`snap-time-machine` in [dashboard-snapshot.md](./dashboard-snapshot.md)). Tap the date field, the left arrow for an earlier month, and the day: the note `Time machine: balances as of <day>. …` shows, the totals and rows equal the Mac's for that day, and no check lines show. Scroll: the note stays at the top, and no row shows through it. `KEYCODE_HOME`, wait, and start Saldo again: the same day. Push a later copy with another amount before that day: within 10 s the stamp and the day's numbers follow. Tap `Back to live`, then pick again and tap the `×` in the field: both return to live with the check lines. Pick a day, `am force-stop` and start: live.
- **Refresh (`pa-refresh`).** Push a later copy over the synced file and tap the refresh icon: the stamp, the bucket's `Off` and Left to Spend follow.
- **Replaced (`pa-replaced`).** Open the folder in the Files app with `adb shell am start -a android.intent.action.VIEW -d "content://com.android.externalstorage.documents/document/primary%3ADownload%2FPhone" -t vnd.android.document/directory`, long-press `saldo-phone.db` (`adb shell input swipe x y x y 900`), tap `Delete` and `OK`, push a later copy, and start Saldo again: the later stamp shows with no note. `adb shell dumpsys activity permissions | grep -c "tree/primary%3ADownload%2FPhone"` stays 1. Before this branch the app kept a grant on the file itself, the Files-app delete dropped it to 0, and Saldo said `Saldo can no longer read the file. Open it again.`, which is what the user saw after a MEGA sync on 2026-11-29.
- **Watch (`pa-watch`).** With Saldo in front, note `adb shell run-as com.teamsumbal.saldo ls` (one `saldo-phone-<n>.db`), wait 25 s: `<n>` stays. Then replace the file the way a sync app with storage access does: push a later copy into `/sdcard/Download/Phone/.debris/incoming.tmp`, `mv` the old file into `.debris`, and `mv` the new one into place. Within about 10 s, with no tap, the stamp follows.
- **Unreadable (`pa-unreadable`).** Push the first 150000 bytes of a later copy (touched first) over the synced file: within 10 s the amber note says the file could not be read and that Saldo reads it again when it changes, and the last copy stays. Push the whole copy: the note goes and the stamp follows, with no tap.
- **Missing and another folder (`pa-missing`, `pa-other`).** With Saldo open, `mv` the synced file into `.debris`: within 10 s the note says the folder has no `saldo-phone.db`. Push a later copy back: it shows without a tap. Then make `/sdcard/Download/Other` with a text file, scroll down, tap `Choose another folder`, and choose `Other`: the same note, with `Choose the folder`, and the numbers stay. Tap `Choose the folder` and choose `Phone`: the note goes. Coming back from the picker also fires a check; `run-as … ls cache` then holds no `incoming-*.db`.
- **Restart (`pa-restart`).** `adb shell am force-stop com.teamsumbal.saldo`, then start it: the kept copy shows at once. `adb shell run-as com.teamsumbal.saldo ls -la .` lists one `saldo-phone-<n>.db` with its WAL files, and `adb shell ls /sdcard/Download/Phone` lists only `saldo-phone.db`.
- **Upgrade (`pa-upgrade`).** Install a build of the file-picking version (before `fix/phone-refresh-after-sync`), pick the file, then `adb install -r` this build over it: the kept copy shows with `Saldo has no access to the Phone folder, so it cannot follow the sync. Choose the folder.` Choose the folder and the note goes.

## Gotchas

- Last driven end to end on 2026-11-29 on the emulator with Saldo Dev copies, on branch `fix/phone-refresh-after-sync`: every sub-feature except `pa-icon`, `pa-totals`, `pa-rows` and `pa-person`, which that branch did not touch (last driven on 2026-11-28 and 2026-11-29). Evidence in `~/Library/Logs/verify-saldo/20261129-1913-fix-phone-refresh-after-sync/`.
- `pa-time-machine`, `pa-totals`, `pa-rows`, `pa-person`, `pa-watch` (a newer file) and `pa-restart` were driven on 2027-01-01 on branch `feat/phone-time-machine`, in run `20270101-153309-feat-phone-time-machine`. The time machine was also driven in Slovak, in dark mode and at 360 dp wide, where the note takes four lines.
- To try another screen size or language, stop the app, then `adb shell wm size 720x1280`, `adb shell wm density 320` and `adb shell cmd locale set-app-locales com.teamsumbal.saldo --locales sk-SK`, and start it. A density change while Saldo runs ends its process. Undo the size with `wm size reset` and `wm density reset`. Undo the language with `adb shell cmd locale set-app-locales com.teamsumbal.saldo` and `adb shell pm clear com.teamsumbal.saldo`, because the web view stays in Slovak until the app's data is cleared. Dark mode (`adb shell cmd uimode night yes`) also shows only after a restart.
- `adb push` over the synced file writes it in place and never takes a grant away, so it cannot show the bug MEGA hit. Only a delete or move through the document system (the Files app here) does. A raw `mv` from `adb shell` keeps even a grant on the file itself.
- MEGA itself was not driven: the user's phone sync is the check that remains. The user's MEGA app syncs the Phone folder to a folder in the phone's storage.
- `pa-icon` was last driven on 2026-11-29 with the debug APK, on the Pixel launcher's round mask. Other phones' launchers use other mask shapes. The S stays inside Android's 66 dp safe circle, which every mask shape contains.
- Drive the recipe with the debug APK: `run-as` works only on a debuggable app. The phone runs the release APK (see `CLAUDE.md` → Commands), and the two have different keys, so `adb uninstall com.teamsumbal.saldo` before switching between them. The release APK was last checked on 2026-11-28: `apksigner verify --print-certs` shows `CN=Saldo`, `run-as` says `package not debuggable`, and pick, refresh and restart work as with the debug APK.
