# Importing scores and history from other solitaire apps

Research for issue #15 (supports #6). Scope: the personal high-score table and the completed-game log only. In-progress saves are out of scope and neither table may depend on them. No game code changes here.

Status of evidence: PySolFC and AisleRiot findings come from reading upstream source. SolSuite and Microsoft Solitaire Collection findings come from vendor or Microsoft support pages and are location-only; no sample file was inspected, so every format claim for those two is **unverified**.

## Summary

| Source | Where the data lives | Format | Completed-game log | Personal high scores | Verdict |
| --- | --- | --- | --- | --- | --- |
| PySolFC | `statistics.dat` in the PySolFC config directory (`~/.config/PySolFC` on Linux) | Python pickle of a `Statistics` object | Yes, per player | Aggregates only (best/average time, moves, score) | Best candidate, but pickle needs a safe reader |
| AisleRiot | GConf key `/apps/aisleriot/statistics`, or one config group per game (non-GNOME builds), later GSettings/dconf builds differ by version | Plain strings and integers | No | No (counters only) | Aggregate counters only |
| SolSuite | A "Store Folder" (`%APPDATA%\SolSuite` on Windows 7+), shown in Tools > Options > Settings | Unknown, not documented | Unknown | Unknown | Blocked on a user-supplied sample |
| Microsoft Solitaire Collection | `%LOCALAPPDATA%\Packages\Microsoft.MicrosoftSolitaireCollection_8wekyb3d8bbwe\LocalState\UserData\<Guest or account>\Statistic\Statistic.ark` | Unknown `.ark`, not documented | Unknown | Unknown | Blocked, and stats may be re-synced from the account |

Short answer: only PySolFC exposes enough to fill both tables, and only partly. Nothing documented provides a source deal identifier that maps onto our deal tuple, so imported records must never claim to be replayable.

## PySolFC

Source read: `pysollib/app_statistics.py`, `app_stat.py`, `stats.py`, `app.py` upstream.

- The file is `statistics.dat` (`self.fn.stats = os.path.join(self.dn.config, "statistics.dat")`), written with Python `pickle`. Reading arbitrary pickles executes code, so an importer must not call a generic unpickler. Use a restricted unpickler that only resolves the few `pysollib` classes by name and rejects everything else, or convert out-of-process. Prefer asking the user to export from PySolFC's own statistics dialogs (full log and session log are written as text) as a fallback.
- Per-player `prev_games[player]`: a list of tuples. The newest layout is `(game.id, game number, status, start_time, total_elapsed_time, VERSION_TUPLE, score, casino_score, GAME_VERSION)`. Older files have 5, 7 or 8 elements; upstream pads them, and we must as well. Game number is a string (16 characters for some games), not a numeric seed.
- `games_stats[player][gameid]` holds counters and running results: played, won, lost, perfect, plus time, moves, total moves, score and casino score each with min, max and average. These feed a high-score table (best score, fastest time, fewest moves) but individual high-score entries with dates do not exist.
- `status`: negative values are not logged; `0` is a loss, positive is a win (`getSessionStats` treats `> 0` as won). Treat other values as unknown and report them.
- Player names are free text keys. `all` is a pseudo-game key and must be skipped. Demo and other pseudo-players should be listed for the user to choose, not imported silently.
- Variant mapping: PySolFC uses numeric game ids, with some "protected" ids remapped upstream. Build an explicit table id to our variant profile. Anything unmapped is reported, not guessed. Rule differences (for example draw count) mean a PySolFC game maps to a variant profile only if its rules match ours.
- Field availability: player yes, variant yes, date (start time, epoch seconds), result yes, score yes (may be 0 when the game has no scoring), duration yes, move count only in aggregates (not per game), source deal id only as an opaque game number.

## AisleRiot

Source read: `src/conf.c` (3.22).

- GConf builds keep one flat string list at `/apps/aisleriot/statistics`, five entries per game: name, wins, total, best, worst (best/worst are reset to 0 when outside 1 to 6000, and they are times in seconds in the UI). Names are the module name with `.scm` and `-` replaced by `_`.
- Non-GNOME builds keep a `Statistic` list of four integers per game config group.
- Current GNOME releases use GSettings, but the source read does not use it for statistics, and no current on-disk location was verified. Treat as needs a sample from a recent release before promising anything.
- Contents are counters only: no dates, no per-game results, no scores. Importable at most as an imported-summary row per variant (wins, played, best time), never as game-log entries.

## SolSuite

- Public support documentation says all configuration and statistics files are in one Store Folder, backed up and restored by copying every file. No file names or formats are published.
- SolSuite is the product that motivates #6, so this is the highest-value target. Without a sample we cannot say what it records (per-game history, per-game best scores, deal numbers). Do not reverse engineer any protected or online-leaderboard data; read only user-chosen local copies, read-only.
- Next step: Martin supplies a sanitized copy of a Store Folder (or a few files), then we write down the format.

## Microsoft Solitaire Collection

- Statistics sit in `Statistic.ark` under the app's `LocalState\UserData` per account (or `Guest`). Daily challenge and award data are separate `.ark` files; the Star Club has its own folder.
- No export exists. Format unknown. Reports indicate stats can reappear after deletion, suggesting a cloud copy tied to the Microsoft account, so a local file may not be the source of truth.
- Windows only, so on Linux the user would have to copy the file out of a Windows install. Low priority.

## Proposed design for the importer (when we build it)

- One read-only reader per source, each declaring supported versions. A file with an unknown version or layout fails with an explanation and is left untouched.
- Dry-run preview first, separately for the high-score table and the game log. Columns: player, variant, date, result, score, duration, move count, source deal identifier, each shown as absent when the source lacks it. A summary lists unmapped variants, skipped rows and missing fields.
- Imported rows carry `source = {app, app version if known, file hash, original row index}` and are shown and ranked separately from native scores.
- Deduplicate reimports by `(source app, player, source game id, source game number, start time)`, falling back to the file hash plus row index when fields are absent.
- Never copy source assets, never touch the source file, never decode leaderboard submission tokens.
- Imported records do not claim a reproducible deal. The native record stays tied to the rule profile, deal algorithm revision and seed, and imported ones get none of those.

## Open questions

1. Can Martin provide a sanitized SolSuite Store Folder sample? This unblocks the most useful importer.
2. Is a PySolFC-only first importer, with a restricted unpickler, worth building before SolSuite is understood?
3. Should AisleRiot counters appear as summary rows or be left out?
