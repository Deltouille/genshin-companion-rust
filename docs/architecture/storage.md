# Storage: the data folder, SQLite, backups, snapshots

Everything the player enters or imports is in one folder, and the database in it is the single source of truth.
This page is the "how"; the rules themselves (non-negotiable) are in `CLAUDE.md` under "Data-safety rules".

## The data folder

```text
<root>/wishes.db            the database
<root>/wishes.db-wal, -shm  SQLite's write-ahead log
<root>/.lock                held while a process has the folder open
<root>/backups/             automatic and manual backups of the database
<root>/imports/             a copy of every imported file, as received
<root>/game-data/           optional newer game data (items.json, banners.json, planner.json, archive.json)
<root>/cache/images/        the game's images, downloaded on first use (and blur/ for the backdrops)
<root>/settings.json        this computer's preferences
```

`AppPaths` (`crates/wish-core/src/paths.rs`) names each. The root is the OS data folder
(`~/.local/share/genshin-companion`, `%APPDATA%\genshin-companion\data`,
`~/Library/Application Support/genshin-companion`), or the folder `GENSHIN_COMPANION_DATA_DIR` names (the former `GENSHIN_WISHES_DATA_DIR` still works). On the first start after the
rename, a former `genshin-wishes` folder is copied (`copy_data_folder`) and left as it was.

**One process at a time.** `AppPaths::lock` takes `.lock`; a second app start says the app is already open, and
`wishctl`'s writing commands stop. A folder that can't be locked (some network drives) still opens.

**Every file written outside the database** goes through `write_atomic`: a temporary file, fsync, rename, fsync of
the folder. Readers see the old file or the new one, never half.

## The database

`Store` (`crates/wish-core/src/store/`) opens it with WAL, `synchronous = FULL`, foreign keys on, and
`trusted_schema` off. Every table is `STRICT`.

```mermaid
erDiagram
    accounts ||--o{ imports : "imported into"
    accounts ||--o{ wishes : has
    accounts ||--o{ manual_counters : has
    accounts ||--o{ wish_links : has
    accounts ||--o{ plan_entries : plans
    accounts ||--o{ inventory : owns
    accounts ||--o{ owned_characters : owns
    accounts ||--o{ owned_weapons : owns
    accounts ||--o| battle_pass : has
    accounts ||--o{ chronicle : keeps
    accounts ||--o| account_profiles : "HoYoLAB says"
    imports ||--o{ wishes : added
    imports ||--o{ wish_links : recorded
    imports ||--o{ manual_counters : added
    wishes ||--o| wish_links : "game id of"
    plan_entries ||--o{ plan_custom_costs : "custom costs"
    plan_entries ||--o{ plan_custom_materials : "custom materials"

    accounts {
        int id PK
        text label
        text uid UK "null until known"
        text server "null until known"
    }
    imports {
        int id PK
        int account_id FK
        text source "paimon-json, paimon-excel, snapshot, uigf, api, manual"
        text imported_at
        int added
        text undone_at "set by undo"
    }
    wishes {
        int account_id PK
        text id PK "the game's id, or a deterministic one"
        text gacha_type "100 200 301 302 400 500"
        text time "server-local wall clock"
        int seq "position among same-time wishes"
        text name "English, as the game names it"
        text item_type
        int rarity
        text source "api, paimon, manual"
        int import_id FK
    }
    wish_links {
        int account_id PK
        text wish_id PK "a migrated wish"
        text api_id UK "its game id, learned later"
        int import_id FK
    }
    manual_counters {
        int account_id PK
        text pool PK
        int total
        int pity5
        int pity4
    }
    plan_entries {
        int id PK
        int account_id FK
        int position "the order shares the inventory"
        text character_key "or weapon_key, or a custom name"
        int level_from_to "and phases, talents"
        int stars "custom entries"
    }
    inventory {
        int account_id
        int material_id "or name, for a typed one"
        int count "> 0: 0 removes the row"
    }
    owned_characters {
        int account_id PK
        text character_key PK
        int level_phase_constellation
        int talents
        int favourite
    }
    chronicle {
        int account_id PK
        text kind PK "abyss, theater, diary"
        int period PK "the game's number, or YYYYMM"
        text fetched_at
        int ended "over when fetched: final"
        text data "HoYoLAB's JSON, whole"
    }
    owned_weapons {
        int id PK "one row per copy"
        int account_id FK
        text weapon_key
        int level_phase_refinement
        text holder_key "one copy per holder"
    }
```

What the tables hold:

- **`wishes`**: each wish as its source recorded it, never a computed value (pity, banner, 50/50 are worked out
  again from these rows: [wishes.md](wishes.md)). Its id is the game's for wishes from the game, else a
  deterministic one (`WishId::paimon`, `manual`, `made_up`), so the same file imported twice gives the same ids.
- **`wish_links`**: a migrated wish (from paimon.moe, which kept no game id) gets its game id here once an import
  from the game recognises it; the wish itself is never rewritten.
- **`imports`**: one row per account per import, the log Settings shows. Undo marks it `undone_at`, never deletes
  it.
- **`manual_counters`**: counters paimon.moe's manual mode typed by hand, kept as they were.
- **`plan_entries`**, **`plan_custom_costs`**, **`plan_custom_materials`**: each account's plan, in order. Costs are
  never stored: they come from the game data each time.
- **`inventory`**: what each account has, by material id, or by name for a material the game data lacks. An id
  or a count out of range when read back (a file restored from elsewhere) is an error, never another material.
- **`owned_characters`**, **`owned_weapons`**: the collection. A character holds at most one weapon copy (a unique
  partial index).
- **`battle_pass`**: each account's Battle Pass, one row written whole: the level, the start of the period it was
  reached in, the Gnostic Hymn, the reward plan, whether the planner counts it, the series picked for its boxes
  (material ids, null when left to the plan; [planner.md](planner.md)). Not in
  snapshots: a pass lasts one period.
- **`chronicle`**: each Spiral Abyss and Imaginarium Theater period and each Traveler's Diary month HoYoLAB showed,
  its answer kept whole, whether the period was over when fetched (then the row never changes), and when
  ([chronicle.md](chronicle.md)). An account with a chronicle can't be removed.
- **`account_profiles`**: what HoYoLAB said of an account's player at the last sync the player confirmed: the
  nickname in the game and the profile picture chosen there (its https address on HoYoverse's servers). Shown
  beside the account (`Store::account_profile`), never computed with; a sync that brings neither keeps the last.
  Not in snapshots: the next sync brings it back. It goes with its account.

| Store's files | Methods |
| --- | --- |
| `crates/wish-core/src/store/mod.rs` | `open` (migrate, back up), `take_changed` |
| `crates/wish-core/src/store/accounts.rs` | `accounts`, `account_profile`, `add_account`, `identify_account`, `rename_account`, `remove_account` |
| `crates/wish-core/src/store/wishes.rs` | `wishes`, `manual_counters`, `links`, `known_api_ids`, `delete_manual_wishes` |
| `crates/wish-core/src/store/import.rs` | `apply_import`, `undo_import`, `recent_imports` |
| `crates/wish-core/src/store/plan.rs`, `inventory.rs` | the plan and the inventory, one transaction per write |
| `crates/wish-core/src/store/battle_pass.rs` | `battle_pass`, `set_battle_pass` |
| `crates/wish-core/src/store/collection.rs` | the collection, `sync_targets`, `apply_sync`, `apply_hoyolab`, `apply_good` |
| `crates/wish-core/src/store/chronicle.rs` | `chronicle`, and the records a sync or a snapshot writes |
| `crates/wish-core/src/store/merge.rs` | a snapshot's collection, plan and inventory merged in |
| `crates/wish-core/src/store/backup.rs` | backups, pruning, restore |
| `crates/wish-core/src/store/sql.rs` | how the domain's types are stored: `ToSql`/`FromSql` for the text enums (`sql_text!`), rarities, wish times and ids |

### What a write tells the app

`Store::take_changed` returns which accounts' analyses the writes since the last call may have changed: their
wishes, manual counters or server (`Changed::Accounts`), or `Changed::All` once opened or after a restore. A write
that changes one of those calls `Store::changed`, or the app keeps a stale analysis.

### Migrations

`crates/wish-core/src/store/schema/NNN_*.sql`, listed in `MIGRATIONS` in `crates/wish-core/src/store/mod.rs`.
`PRAGMA user_version` counts those that ran. Each runs in its own transaction, after a `before-migration` backup.

| Migration | What it added |
| --- | --- |
| `001_initial.sql` | accounts, imports, wishes, manual counters |
| `002_links_and_undo.sql` | wish links, `imports.undone_at`, the counters' `import_id` |
| `003_planner.sql` | the plan and custom costs |
| `004_inventory_and_custom_characters.sql` | the inventory, custom characters' materials |
| `005_planner_weapons.sql` | weapon entries |
| `006_planner_custom_weapons.sql` | custom weapons |
| `007_collection.sql` | the collection; plan and inventory per account |
| `008_battle_pass.sql` | each account's Battle Pass |
| `009_battle_pass_picks.sql` | the series picked for the pass's boxes |
| `010_chronicle.sql` | the chronicle |
| `011_account_profiles.sql` | what HoYoLAB says of each account's player (nickname, profile picture) |
| `012_plan_paused.sql` | a plan entry the player paused (`plan_entries.paused`): kept, left out of the costs, the share-out and the resin |

Never edit a migration that shipped: add the next one and append it. A negative `user_version` (no app writes one,
and it would skip every migration) is refused untouched (`Error::SchemaDamaged`), and a restore takes nothing below
1. A database with a newer `user_version` is
refused untouched (`Error::SchemaTooNew`): it was written by a newer app.

## Backups

`backups/wishes-<UTC time>Z-<reason>.db`, made with SQLite's backup API, so each is a complete database.

| Reason | When |
| --- | --- |
| `before-import`, `before-sync` | before an import, a HoYoLAB sync or a GOOD import |
| `before-undo`, `before-restore`, `before-delete`, `before-removing-account` | before undoing an import, restoring a backup, deleting wishes counted by hand, removing an account |
| `before-migration` | before the schema changes |
| `daily` | at the first open of a day |
| `manual` | Settings → Back up now |
| `before-counting`, `before-planning` | counting by hand, editing the plan or the collection: at most one an hour each |
| `before-chronicle` | the chronicle synced on its own ([chronicle.md](chronicle.md)): at most one an hour |

The hourly ones are kept apart (the newest `KEEP_HOURLY_BACKUPS`, 10) from the others (the newest `KEEP_BACKUPS`,
30), so a long session of clicks can't push the backups of real imports out. Backups sort by the instant in their
name; older names in local time without the `Z` still read.

**Restoring** replaces the whole database with a backup, after a `before-restore` backup of the current one. A file
holding a trigger or a view is refused: the app makes none, and one could act on the next import.

## Undo

Every row an import adds carries its `import_id`: wishes, links, manual counters. `undo_import` takes a backup,
deletes exactly those rows (and the links later imports recorded on the wishes going), and marks the import
undone. A snapshot's collection, plan and inventory carry no `import_id`, since they are merged rather than added:
undoing a snapshot import removes its wishes, and its `before-import` backup undoes the rest.

## Snapshots and the mirror

A snapshot (`crates/wish-core/src/snapshot.rs`) is the app's own lossless export: every account with its wishes,
manual counters, game ids, characters, weapons, plan, inventory and chronicle. The collection, plan and inventory are written
as records of the format's own (`SnapshotCharacter`, `SnapshotPlanEntry`…), not the app's types, so changing a
type never changes the file.

- Format `genshin-wishes-snapshot` (the app's former name, kept so every file still reads), version 4 (the
  chronicle, each period's HoYoLAB answer whole; a paused plan entry says `"paused": true`); versions 1 (wishes only),
  2 (no chronicle) and 3 (no entry paused) still read; a newer one is refused.
- Importing one merges it (`AccountBatch::extras`, `store/merge.rs`): characters and weapon copies added or raised,
  never lowered; plan entries not planned yet added (paused if they were); materials the account has none of added; the chronicle's
  periods merged by its own rule (one kept once over stays). The same snapshot twice changes nothing.
- The **mirror** is a snapshot written to a folder the player chose (synced by Syncthing, Nextcloud…), under one
  fixed name (`MIRROR_FILE`), a moment after the last change ([app-state.md](app-state.md)).

**Files written outside the database must keep reading.** `crates/wish-core/tests/formats.rs` reads the frozen
witnesses in `crates/wish-core/tests/fixtures/witness/` (a version 1 snapshot written by 0.5.0, version 2 by
0.6.0, version 3 by the code that introduced it, a `settings.json` of 0.6) and checks the writer still writes the
current version. Never edit or regenerate a witness: a format change gets a new version and a new witness written
by the app that introduces it.

## `settings.json`

`Settings` (`crates/wish-core/src/settings.rs`): the mirror folder, the game folder, counting by hand, the resin
options, the language, the sidebar folded to a rail or not, and what goes with the HoYoLAB login the keyring keeps
(its game UIDs, when the chronicle last synced; never the login, which is in the system keyring only). They describe this computer, not the data, so they are not in the database or its
backups. A field added later gets `#[serde(default)]`. A file that doesn't parse is set aside as
`settings.json.<UTC time>.damaged` (the next save would otherwise replace it, and the mirror folder with it).

## When the app can't start

A failure before the main window, and every panic, goes to `genshin-companion-errors.txt` in the user's cache
folder (`paths::user_cache_dir`; readable by the user only, started over past 256 KiB), and before the window also
to a small window of its own (`crates/wish-app/src/startup_error.rs`): release builds on Windows have no console.
