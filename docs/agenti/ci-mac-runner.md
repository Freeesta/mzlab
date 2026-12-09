# The owner's Mac as a runner of main

The owner's Mac (Apple silicon) can take the macOS universal build of `app-main.yml` (label `mzlab-mac`), so that job leaves the GitHub queue (owner's choice, 9 Dec 2026). When the Mac is off, asleep or on battery, GitHub's `macos-latest` builds it as before; nothing else changes.

**Not installed** (owner, 9 Dec 2026): a trial on the owner's MacBook (8 cores, 16 GB, disk 97 % full) ran out of memory linking `mzlab-feat` in an 8 GB Docker VM and was worth less than one GitHub runner. The scripts stay for a bigger machine; with no runner the variable is never fresh and every build stays on GitHub.

## How a job reaches the Mac
- `app-main.yml` calls `desktop.yml` with `mac_runner: true`; no other caller sets it (a release never runs on the Mac: `release.yml` builds on clean GitHub runners).
- The `plan` job of `desktop.yml` puts `runner: [self-hosted, macOS, mzlab-mac]` into the macOS matrix row only on `refs/heads/main`, not a pull request, and only when the repository variable `MZLAB_MAC_SEEN` (Unix time) is under 600 s old; the log line says so. `build` uses `runs-on: ${{ matrix.runner || matrix.os }}`.
- `MZLAB_MAC_SEEN` is written every 2 minutes by `tools/mac_runner/heartbeat.sh` while the runner process is up and the Mac is on mains power. A job queued for a Mac that falls asleep is cancelled by the next `app-main` run (its build group cancels the run in progress) or waits until the Mac wakes.

## Security
- Separate hidden standard user `mzlabci` (no admin, no access to the owner's home); the runner and the heartbeat are launchd daemons with `UserName` = that user.
- The job-started hook `tools/mac_runner/job_started.sh` fails any job that is not `push`, `schedule` or `workflow_dispatch` on `refs/heads/main` of `Freeesta/mzlab`, so a pull request that edits a workflow to name the label is refused before its first step. Keep "Require approval for all outside collaborators" in Settings > Actions.
- The heartbeat token is fine-grained, `Variables: read and write` on this repository only, in `/Users/mzlabci/.mzlab-heartbeat-token` (mode 600). No other secret is stored on the Mac. During an `app-main` build the updater key (`secrets: inherit`) is in the job's memory, as on a GitHub runner.

## Install, check, remove (owner, in Terminal, or through Remote Control)
1. Token: github.com > Settings > Developer settings > Fine-grained tokens > Generate: repository `Freeesta/mzlab` only, permission Variables: read and write, expiry 1 year.
2. `xcode-select --install` once; `gh auth login` as the owner.
3. `MZLAB_HEARTBEAT_TOKEN=<token> bash tools/mac_runner/install.sh` (asks for the Mac password).
4. Check: Settings > Actions > Runners shows `mzlab-mac-<name>` Idle; Settings > Variables shows `MZLAB_MAC_SEEN` changing; Actions > app-main > Run workflow, the plan log says "macOS build on the owner's Mac".
5. Remove: `bash tools/mac_runner/uninstall.sh`.

## Why only the macOS build
The heavy load of main is Linux (`test`, `rust`, `sito-rust`: about 260 of 520 runner-hours a day, stat-ci 7-8 Dec 2026). On Apple silicon those jobs would run in an arm64 Linux VM, and parity and golden tests (byte for byte, x86_64 reference) are not proven there. Trial first: queue row CI-MAC-LINUX-TRIAL. Tests: `tests/test_mac_runner.py`.
