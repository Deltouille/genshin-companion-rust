# `wish-app`: the shell and the pages

## The shell

`Shell` (`crates/wish-app/src/shell/`) is the window, laid out as HeroUI Pro's AppLayout with its default sidebar: the
sidebar along the window's left edge, on the surfaces' colour with a hairline at its right, beside a column of the navbar
and the page shown. It holds no page logic. Its measures are HeroUI Pro's ([ui.md](ui.md), "The look").

- **The sidebar** is 15 rem wide (HeroUI's 240 px). Its toggle in the navbar, `Ctrl+B` (`⌘B`, the `ToggleSidebar`
  action, also in the menu) fold it to a 3 rem rail of icons, each with its name in a tooltip; a feature's icon opens
  a menu of its pages beside it. The app's name is left out of the rail. Its width slides in
  200 ms, not when the window opens nor when the system asks for less motion. Folded or not is a setting
  (`sidebar_collapsed` in `settings.json`, `Shell::toggle_sidebar`).
- **The navbar** stays over the page as it scrolls: the toggle, then the breadcrumbs (the feature's icon and name in
  the muted text colour, then the page; one of the app's own pages, its icon and name), and at its right end the
  account menu, as HeroUI Pro's AppLayout has its user's: the account's avatar (`wish_ui::avatar`: the profile
  picture its player chose in the game once a HoYoLAB sync brought it, else its initial), opening a menu
  headed by the account (name, the nickname in the game, UID, server) with Switch Account, Edit This Account and Settings. Switch Account
  (`Shell::open_account_switch`) is a dialog of every account (its UID, server and wishes, the one shown ticked) and
  Add an Account; a click shows that account (`Shell::switch_account`) and closes it.

| File | What it does |
| --- | --- |
| `crates/wish-app/src/shell/mod.rs` | `Shell`: creates the session and every stateful page once, the actions, the render (loading, failure, the page), the notices layer |
| `crates/wish-app/src/shell/page.rs` | where the window can go: `Page`, `Feature`, `OverviewTab`, `WishPage`, `ArchivePage` |
| `crates/wish-app/src/shell/navigation.rs` | `navigate`, `open_overview`, `toggle_group`, opening a character or weapon page; leaves a history page the account shown has no wishes for (`follow_account`) |
| `crates/wish-app/src/shell/dialogs.rs` | dialogs opened from outside their page: the menu's commands, the screenshot tool, one page asking another |
| `crates/wish-app/src/shell/sidebar.rs` | the sidebar: the app's name, the Overview, one folding group per feature, Import, Settings, Credits; folded, the rail and its menus |
| `crates/wish-app/src/shell/navbar.rs` | the navbar over the page: the sidebar's toggle, the breadcrumbs, the account menu |
| `crates/wish-app/src/shell/account.rs` | the account menu and the Switch Account dialog |

### Routing

Two levels: `Page::Overview(OverviewTab)`, `Page::Wishes(WishPage::History(Pool))`,
`Page::Archive(ArchivePage::…)`, `Page::Planner`, `Page::Chronicle(ChroniclePage::…)`, then the app's own `Page::Imports`, `Page::Settings`,
`Page::Credits`. A feature is a `Feature` and a `NavGroup` in the sidebar; clicking its header folds or unfolds
its pages and opens none (its pages do). Opening a page unfolds its group.

```mermaid
graph LR
    sidebar["Sidebar entry"] -->|"navigate"| shell["Shell"]
    page["A page's link"] -->|"on_navigate callback"| shell
    menu["Menu / shortcut"] -->|"action"| shell
    shell -->|"sets page, calls the page entity"| entity["HistoryView::set_pool,<br/>CharactersView::show_character…"]
    shell -->|"render"| shown["The page shown"]
```

`navigate` keeps the page valid: a banner type the account has no wishes in becomes its first one with wishes, or
the Overview. The Overview's entry reopens the tab shown last.

### Pages don't know each other

A page asks the shell instead of switching itself: the Overview gets an `on_navigate` callback (and `on_details`,
which opens a banner type's history on its Statistics tab, and `on_period` for its chart, whose period the shell keeps),
Archive →
Resources an `EditMaterial` callback that opens the planner's inventory dialog over it, its counts alone without the
plan's rows, through `Shell::edit_material` (the planner's own button, `Shell::open_inventory`, goes to the planner
and shows the plan too). A page that needs another page's dialog goes through the shell the same way.

The screenshot tool and the headless tests drive the window with the same `Shell::open_…` methods
(`open_custom_entry`, `open_planner_add`, `open_hoyolab_preview`, `open_good_preview`, `open_account`,
`show_all_fives`…), so each
dialog can be shot without clicks.

## The shape of a page

| Kind | When | Examples |
| --- | --- | --- |
| `RenderOnce` component with props | no state of its own; built by the shell on each render from the library and the session | `Overview`, `Imports`, `Credits` |
| Entity created once by the shell | state that must survive a render: a table, sliders, filters, a running task, dialogs that call back | `HistoryView`, `PlannerView`, `CharactersView`, `WeaponsView`, `ResourcesView`, `ChronicleView`, `SettingsPage` |
| Entity with no view | a service several pages and the menu start | `ImportFlow` |

A big page splits as the planner does:

```mermaid
graph LR
    library[("Library")] --> rebuild
    sliders["The view's own state<br/>sliders, filters"] --> rebuild
    rebuild["View::rebuild()<br/><i>on every notify</i>"] --> model["model.rs<br/>pure functions → plain data<br/><i>tested without GPUI</i>"]
    model --> render["View::render()<br/><i>only reads the model</i>"]
    render --> sections["sections/*.rs<br/>RenderOnce components"]
    sections -->|"clicks through Actions callbacks"| view["The view's methods"]
    view -->|"writes"| library
```

- The **entity** (`mod.rs`) holds the page's own state and its actions.
- **`model.rs`** works out everything the page shows as plain data: names, numbers, tiles, tooltips, pictures
  named by key or id. Pure functions, tested alone. Worked out again when the library, the account or the page's
  state changes, never in `render`.
- **`sections/`** draw the model. Each is a `RenderOnce` with props; clicks go back through callbacks (the
  planner's `Actions`), and none reads or writes the library.
- Never read the view's own entity inside its render (it is being updated): pass the view, or a weak handle.

## The features

| Folder | Pages | The files |
| --- | --- | --- |
| `crates/wish-app/src/features/overview` | the app's home: the account in figures, a tab each | `mod.rs` (frame, empty states, grids), `wishes/` (totals, a compact card per banner type, the latest 5★, the monthly chart and its period, pity), `characters.rs` (totals, the characters out and owned by version, donuts of constellations, levels and talents, what raising them cost, by element, weapon and region), `weapons.rs` |
| `crates/wish-app/src/features/wishes` | the wish history of each banner type | `history/` (`mod.rs` the view, `model.rs` rows and cells, `table.rs`, `charts.rs`, `banners.rs`, `manual_counting.rs`), `import/` (`ImportFlow`, the game import dialog) |
| `crates/wish-app/src/features/archive` | Characters, Weapons, Resources | `characters/`, `weapons/`, `resources/` (each a view, a model, a list, a page), `filters.rs` (the filter bar and its drawer), `shared.rs` (the list card, the hero banner, stats), `card_rows.rs` (the cards in rows, only those near the window built) |
| `crates/wish-app/src/features/planner` | the ascension planner | `mod.rs` (the view), `controls.rs` (sliders), `model.rs`, `sections/` (`still_needed`, `card`, `materials`, `drag`), dialogs: `add.rs`, `custom.rs`, `inventory.rs`, `resin.rs` |
| `crates/wish-app/src/features/chronicle` | the Spiral Abyss, the Imaginarium Theater, the Traveler's Diary | `mod.rs` (the view, the period pickers, shared pieces: figures, a character's tile, the chart over the periods), `model.rs`, `abyss.rs`, `theater.rs`, `diary.rs` |
| `crates/wish-app/src/features/imports` | the Import page | `mod.rs` (a card per source), `hoyolab/` (the sync dialog: form, fetch, preview, model), `good/` (the GOOD import dialog and its model) |
| `crates/wish-app/src/features/settings` | Settings | `mod.rs` (the tabs, rows), `accounts.rs`, `data.rs`, `backups.rs`, `mirror.rs`, `imports.rs`, `export.rs`, `images.rs` |
| `crates/wish-app/src/features/credits` | Credits | the notices the licences require, and the open-source licences dialog |

More on each feature's logic: [wishes.md](wishes.md), [planner.md](planner.md),
[collection-archive.md](collection-archive.md), [chronicle.md](chronicle.md), [imports.md](imports.md).

## Layout

- `PageFrame` (from `wish-ui`) is every page's frame: the title, actions, a toolbar, the body. `.max_width` centres
  title and body in a column (Settings, Import, Credits). Settings shows one of three tabs (General, Accounts, Data:
  `SettingsTab`), its groups in one column.
- `shell::content_width(window, cx)` is a page's content width (the window less the sidebar as it is, folded or not,
  and the page padding), for
  layouts that size from it: the planner's columns, the archive's rows of cards, the character hero.
- The archive's cards (Characters, Weapons, Resources) are laid out in rows by `CardRows`
  (`crates/wish-app/src/features/archive/card_rows.rs`), which builds only the rows within half a window of the
  visible ones: drawing all of a page's cards (523 materials, each a button) took 20 to 30 ms a frame, on a scroll,
  a hover or any animation frame. The cards are all one size for this (`shared::card_height`).
- Dialogs open with `wish_ui::open_dialog` (HeroGPUI's modal, drawn by the window's `wish_ui::Root`); widths come
  from `window.rem_size()`. Alert dialogs take
  `.footer(dialog_footer(button(…).danger()…))`.
- The archive's filters and the planner's Battle Pass open in a drawer, `wish_ui::Drawer`, deferred over the page:
  the app's own, kept from before HeroGPUI, over the whole window (the sidebar and the navbar too). Its owner keeps
  a `DrawerState` and closes it in two steps (Closing, then Closed `drawer_slide` later).

Components and the look are in [ui.md](ui.md); GPUI's habits and pitfalls in [gpui.md](gpui.md).
