# GPUI and HeroGPUI here

- Depend on `herogpui` (pinned `=0.17.1` in the workspace `Cargo.toml`), which re-exports the official `gpui =0.3.0`
  it is built on. The workspace lists `gpui` too, at the same version, only because `#[derive(IntoElement)]`
  expands to `::gpui::` paths; two GPUI versions in one build don't interoperate, so raise both together.
- Name GPUI's types from `gpui::` and HeroGPUI's from `herogpui::`: `herogpui::*` re-exports GPUI with HeroUI's
  spelling winning for eight names (`FontWeight`, `Size`, `Menu`…). The pages use `wish-ui`'s controls, never
  HeroGPUI's directly ([ui.md](ui.md)).
- Startup is `herogpui::application()` → `wish_app::init(cx)` (`wish_ui::init`: the font, HeroGPUI's
  `ThemeProvider` with the app's two themes, its locale) → `cx.open_window(…)` with `Shell::window_root`, a
  `wish_ui::Root` that draws the dialogs (`crates/wish-app/src/main.rs`). GPUI's `open_window` returns a task: await it (`cx.spawn`) to learn that
  the window failed.
- This GPUI differs from older docs and examples. Check the real API in the sources rather than from memory:
  `~/.cargo/registry/src/index.crates.io-*/{herogpui-components-0.17.1,herogpui-theme-0.17.1,gpui-0.3.0}`. HeroGPUI's
  agent skill is `.agents/skills/herogpui` (a git-ignored copy of its repository's `skills/herogpui`); its whole API
  reference is `llms.txt` in its repository.
- Rust 1.100 at least (HeroGPUI's `rust-version`).
- Do blocking work (HTTP with `ureq`, file I/O, SQLite) on the background executor, never on the UI thread.
- Colours come from `cx.theme().colors` (HeroGPUI's tokens, `herogpui::theme::ActiveTheme`) and
  `wish_ui::theme::palette`, spacing and sizes from rem helpers. Table column widths are computed from
  `window.rem_size()`.
- Entities: hold `Entity<T>`, read with `.read(cx)`, change with `.update(cx, …)`, hear changes with
  `cx.observe`/`observe_in`, events with `cx.subscribe`. Async work: `cx.spawn(async move |this, cx| …)` on the app
  thread, `cx.background_spawn` off it; a `Task` dropped is cancelled, `.detach()` lets it run. Timers:
  `cx.background_executor().timer(d)`.

## Pitfalls met in this project

- `KeyBinding::new("secondary-…")` panics: `secondary` needs an OS it isn't given. Spell out `cmd-`/`ctrl-` per
  platform (`crates/wish-app/src/lib.rs`).
- HeroGPUI's components are controlled: a `Popover`, `Select` or `Modal` is open while its owner says so
  (`is_open`), and reports a change through `on_open_change`. The shell keeps which menu is open
  (`Shell::open_menu`); `wish_ui::Root` keeps the dialogs open over the page.
- HeroGPUI's field reports its text to a callback on the element, not as an event: `wish_ui::InputState` keeps the
  text and emits `InputEvent::Change` and `PressEnter`, so a page subscribes as before. The same for sliders
  (`wish_ui::SliderState`, `SliderEvent::Release` when the player lets go).
- HeroGPUI's focus root (`app_focus_root`, in `Root`) takes the focus when what had it leaves the tree (a field on a
  page left); an action dispatched then reaches the root only, not the shell's handlers (the menus' import actions).
  `Shell::window_root` handles the menus' actions on `Root` too (`Root::on_window_action`). Never take the focus
  back from what has it: a list just opened (a picker's) takes it before it is drawn, and a popover whose focus leaves
  closes.
- A `Table` with `virtual_rows` builds only the rows on screen, from closures with no `cx`: read the theme's colours
  before (`table.rs`'s `Look`), and change the rows' identity when they change, or the table keeps the rows it
  built. A column without a floor (`min_width`) is sized from the cells it measured, the rows on screen only: give
  every column one. HeroGPUI's own selection draws a column of checkboxes; the wish table selects on a row click.
  Its body is `max_h` tall (400 px unless told), shrinking into a smaller box but never growing into a taller one:
  the wish table passes the window's height, so it fills its card.
- A pressed HeroGPUI button lifts its skin out of the flow to shrink it (GPUI has no paint transform), so a
  full-width button in a box sized by its content loses its width under the pointer, and the release misses it.
  A tall button sized by its content falls the same way to the control's height (32 px), centred in its row: only a
  band across its middle still takes the release. The archive's cards lost most clicks so; give a tall button its
  height (`item_card`, tested by `a_card_takes_a_press_anywhere_on_it`).
  HeroGPUI's popover sizes its trigger to its content: `wish_ui::picker` stretches it (`items_stretch`). A
  headless click that dispatches the press and the release in one go never shows it: the screenshot tool's click
  draws frames while the button is held.
- HeroGPUI's buttons put a `label` before their children: `wish_ui::Button` adds the icon, then the label, as
  children.
- An svg in GPUI paints in its own text colour, not its parent's: `wish_ui::Icon` reads the window's text style when
  it has none.
- Deferred layers paint by priority, then in the order they were registered: HeroGPUI's popovers, lists and modals
  at 0, its tooltips at 10. A layer of the app's own that sits under them (the drawer) stays at 0, so a list opened
  in it, registered after it, draws on top; the notices, which cover everything, at 50.
- Headless captures: overlays animate their entrance on the wall clock; dialogs, menus and images need real sleeps,
  `advance_clock` and `window.refresh()` before the shot (see `crates/wish-app/examples/screenshot.rs`).
- Tests run off the main thread, where building the macOS platform (`platform::current_platform`) panics: headless
  tests give `HeadlessAppContext` a `NoopTextSystem` (`crates/wish-app/tests/shell.rs`). Examples run on the main
  thread and can use the platform's text system.
- Code compiled only on some platforms must not leave dead code on the others: CI runs clippy with `-D warnings` on
  Windows and macOS too.
- `img` sets its own aspect ratio when none is given, which overrides an explicit height: pass `.aspect_ratio(…)`
  with `ObjectFit::Cover`. In a column, an `img`'s own height wins over `aspect_ratio`: give it a height too.
  Absolute children with `h_full()` don't resolve; give them explicit sizes.
- Clipping (`overflow_hidden`) is rectangular: round the child itself to keep a card's corner.
- Without the bundled font, bold and black weights don't render (the default font lacks them). GPUI doesn't vary a
  variable font's weight: bundle static instances.
- `cx.reduce_motion()` says whether the system asks for less motion; HeroGPUI's transitions follow it, a raw
  `with_animation` doesn't.
- A centred window is clamped to the display; the screenshot tool opens tall windows at the origin instead.
- In grids, `row_span` overrides `row_start`: place items with `col_start`/`col_end`/`row_start`/`row_end` (lines
  from 1). Grid items stretch by default. A div without listeners, hover style or cursor inserts no hitbox, so
  content laid over a clickable surface doesn't steal its hover or click (the custom entry dialog's role tiles).
- GPUI lays out every element of a view each time it draws it, on any hover, scroll or animation frame anywhere
  in the window: a page of hundreds of buttons costs 20 to 30 ms a frame. The archive builds only the rows of cards
  near the window (`CardRows`). `AnyView::cached` was turned down: a cached view draws again only when it is notified
  itself, and the entities a page reads that aren't views (a `PickerState`, a field's state) don't notify it, so its
  menus stopped opening; and a scroll moves it, which draws it again anyway.
- Never read an entity inside its own render or update (it is borrowed): pass the view, or a weak handle.
- Banner image files are named by a slug: a `:` in a path makes GPUI take it for a URL.
- On Linux, GPUI's crates need fontconfig through `pkg-config` and link xcb and xkbcommon: outside the Nix dev shell,
  which sets `PKG_CONFIG_PATH` and the linker's paths, a fresh build fails on them.
