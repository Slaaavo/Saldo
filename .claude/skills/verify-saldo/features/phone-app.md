# Phone app on Android

The read-only Android app opens `saldo-phone.db` (the [phone copy](./phone-copy.md)) through Android's file picker, keeps its own copy, and shows the live dashboard: Left to Spend big, the other totals on tap, then accounts with their check lines, buckets and assets, three of each with the rest on tap, and the person switch. It reads the picked file again on start, when it comes back to the screen and on Refresh, and keeps the last good copy when a file cannot be used.

## Sub-features

- `pa-icon` shows the Saldo S on white, whole inside the launcher's round mask, under the name `Saldo`.
- `pa-empty` asks for `saldo-phone.db` before a file was picked.
- `pa-pick` opens the picker, adopts the file and shows the same numbers as the Mac.
- `pa-totals` folds the other totals under Left to Spend until tapped.
- `pa-rows` shows three rows per group and the rest after `Show all N`.
- `pa-person` switches every number to one person.
- `pa-refresh` reads a newer synced file on Refresh and on start.
- `pa-unreadable` keeps the last good copy and says the file could not be read when a sync left it half-written.
- `pa-restart` shows the kept copy after the app is stopped and opened again.
- `pa-wrong` says a picked file that is no phone copy (a PDF, the live `saldo.db`) is not the phone copy, keeps the last copy, and offers `Open the file`.
- `pa-other` opens the picker from `Open another file` at the bottom of the dashboard.

## How to get to it (user POV)

- The Saldo app on the phone, after a MEGA sync of the Mac's `Phone` folder to the phone's storage.
- `Open saldo-phone.db` on the first screen, then the picker's storage root (the device name), the synced folder and the file. The picker's `Downloads` view lists only files Android's media index knows, so a freshly synced file can be missing there.
- The refresh icon next to `Data from <day>, <time>`.

## Driving it with computer use

Preconditions:

- The Android toolchain (see `CLAUDE.md` → Commands), an emulator `saldo_phone` (Pixel 7, `system-images;android-35;google_apis_playstore;arm64-v8a`) and `adb` at `~/Library/Android/sdk/platform-tools/adb`. Start the emulator with `~/Library/Android/sdk/emulator/emulator -avd saldo_phone -no-audio -no-boot-anim -no-snapshot-save` as a background task (sandbox off) and wait for `adb devices` to list `emulator-5554`.
- A built APK: `pnpm tauri android build --apk --debug --target aarch64` with the three environment variables, sandbox off. Install it with `adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.
- A copy from Saldo Dev: copy `~/Library/Application Support/com.teamsumbal.saldo.dev/Phone/saldo-phone.db` to the scratchpad and `adb push` it to `/sdcard/Download/Phone/saldo-phone.db`, which stands in for the MEGA folder.

Drive the emulator with `adb`, not computer use: `adb shell am start -n com.teamsumbal.saldo/.MainActivity` (the launcher's `monkey` refuses), `adb shell input tap <x> <y>` in device pixels (1080 × 2400), `adb shell uiautomator dump /sdcard/ui.xml` then `adb shell cat /sdcard/ui.xml` for element bounds, and `adb exec-out screencap -p > <file>.png` for screenshots, which the Read tool shows at 900 × 2000 (multiply by 1.2 for taps).

- **Icon (`pa-icon`).** `adb shell input keyevent KEYCODE_HOME`, then `adb shell input swipe 540 1900 540 600 300` opens the app drawer. The uiautomator dump has a node with `content-desc="Saldo"` and `text="Saldo"`. A screenshot cropped to its bounds shows the orange and blue S on a white circle, with both pointed tips inside the circle. Tauri's default icon is two yellow and teal rings.
- **Empty (`pa-empty`).** A fresh install shows `Open your Saldo copy` and the button `Open saldo-phone.db`.
- **Pick (`pa-pick`).** Tap the button, the picker's menu, the device root, `Download`, `Phone`, `saldo-phone.db`. The dashboard shows `Data from <the copy's stamp>` and the Left to Spend, accounts and check lines that Saldo Dev's dashboard shows for the same data.
- **Totals (`pa-totals`).** Tap `Other totals`: the other headline totals list under Left to Spend with the Mac's values.
- **Rows (`pa-rows`).** With four or more accounts, three show and `Show all 4` adds the rest.
- **Person (`pa-person`).** Tap the switch and a person: every total and group follows.
- **Refresh (`pa-refresh`).** Change the scratch copy with `sqlite3` (a bucket's `bucket_enabled = 0` and a later `phone_copy_written_at`), push it over the synced file, tap the refresh icon: the stamp, the bucket's `Off` and Left to Spend follow.
- **Unreadable (`pa-unreadable`).** Push the first 150000 bytes of a copy over the synced file and refresh: the amber note says the file could not be read, and the last copy stays.
- **Wrong file and another file (`pa-wrong`, `pa-other`).** Push a small text file as `receipt.pdf` next to the copy. Scroll down, tap `Open another file`, pick `receipt.pdf`: the amber note says the file is not the phone copy, with `Open the file`, and the numbers stay. Tap `Open the file` and pick `saldo-phone.db`: the note goes. Coming back from the picker also fires a refresh; `run-as … ls cache` then holds no `incoming-*.db`.
- **Restart (`pa-restart`).** `adb shell am force-stop com.teamsumbal.saldo`, then start it: the kept copy shows at once. `adb shell run-as com.teamsumbal.saldo ls -la .` lists one `saldo-phone-<n>.db` with its WAL files, and `adb shell ls /sdcard/Download/Phone` lists only `saldo-phone.db`.

## Gotchas

- Last driven end to end on 2026-11-28 on the emulator with the Saldo Dev copy of run `20261128-140423-feat-phone-copy`: all sub-features. Left to Spend 31 171.40 EUR and Total Balance 26 351.40 EUR matched Saldo Dev's dashboard.
- MEGA itself was not driven: the user's phone sync is the check that remains.
- `pa-icon` was last driven on 2026-11-29 with the debug APK, on the Pixel launcher's round mask. Other phones' launchers use other mask shapes. The S stays inside Android's 66 dp safe circle, which every mask shape contains.
- Drive the recipe with the debug APK: `run-as` works only on a debuggable app. The phone runs the release APK (see `CLAUDE.md` → Commands), and the two have different keys, so `adb uninstall com.teamsumbal.saldo` before switching between them. The release APK was last checked on 2026-11-28: `apksigner verify --print-certs` shows `CN=Saldo`, `run-as` says `package not debuggable`, and pick, refresh and restart work as with the debug APK.
