# `wish-ui`: the design system

`crates/wish-ui` is the shared layer (like shadcn's `ui/`): the theme, the typeface, icons, formatting, and the
components every page uses, drawn on HeroGPUI's (HeroUI v3 ported to GPUI, `herogpui =0.17.1`). It depends on
HeroGPUI and on `wish-core`'s types only, never on app state: components take plain data and render it. A piece used
by two pages or more goes here; one used by a single page stays in its feature.

## The look, and the user's choices

**Ask the user which point to change before reworking the look.** These choices were made from screenshots, and
several alternatives were turned down.

- **HeroGPUI's components** (the user's choice on 2026-12-26, over the look recreated on GPUI Kit the day before):
  the controls, popovers, dialogs and the table are HeroGPUI's, themed from `theme.json`, behind `wish-ui`'s
  builders, so the pages kept their code and their look. What changed with them: the pager is HeroUI's (the current
  page on the grey fill; an ellipsis no longer opens a list of the pages it hides), sliders and switches are HeroUI's,
  the wish table selects a row on a click without a column of checkboxes, the charts are drawn here (HeroGPUI has
  none).
- **After HeroUI v3's default theme** (the user's ask on 2026-12-25, with HeroUI's docs in `documentation/heroui/`,
  local): a light grey page, white surfaces edged by a hairline ring and a one-pixel drop instead of a border (HeroUI's
  `shadow-surface`, `theme::surface_shadow`), one blue accent for what is current or primary (the primary button,
  the focus ring, sliders, the open group's icon), the Inter typeface. Colour is kept for the game's data: rarities,
  elements, the item tiles, the charts.
- **Light**: page `#F5F5F5`, cards, menus and dialogs white, the sidebar the page's colour without border, text
  `#18181B`, secondary text `#66666F`, grey fills (buttons, tracks, tiles) `#EBEBEC`, the accent `#006FEE`.
  HeroUI v3's accent (`#0485F7`) gives white text 3.7:1, under the 4.5:1 rule: `#006FEE` is HeroUI v2's, at 4.7:1.
  Its danger red and muted text are darker than HeroUI's for the same reason.
- **Dark**: HeroUI's, near-black: page `#060607`, cards `#18181B`, menus and dialogs `#1A1A1D`, grey fills
  `#27272A`, text `#FCFCFC`, the accent `#006FEE` for fills and `#338EF7` for the ring and sliders. The user turned
  down a near-black dark on 2026-11-21 (below); this one is HeroUI's, kept until they choose again.
- **Open choices** (asked on 2026-12-25, not answered yet): the accent (HeroUI's blue or the former indigo), the dark
  theme (HeroUI's near-black or the former greys), the controls' height (32 px or HeroUI's 36 px), how round
  (HeroUI's, or cards at 16 px).
- **Before** (2026-11-21 to 2026-12-25), the user's choice then: neutral and minimal (they wanted "quelque chose de
  simple, minimaliste"), cool greys, one indigo accent (`#4F46E5`), small corners (6 px controls, 10 px surfaces),
  light cards with a hairline border, a grey dark (`#1B1C20` page, `#222328` cards). **Turned down**, explored on
  2026-11-21 as mock-ups of the real app beside it: "Papier" (warm greys, cards drawn as the page with a hairline, a
  black accent), the kit's own theme (shadcn's neutral greys, a near-black dark), "Monochrome" (greys only, the pills
  kept); and Google Sans Flex, rounder, for Inter. Before that, the app followed **Genshin Impact's menus**
  (2026-11-12 to 2026-11-21): ink-blue slate and parchment, parchment pills, gold for focus and selection, item cards
  with the game's wide bottom right corner. Within it, a gradient page and gold borders, then a closer copy of
  genshinlist.vercel.app (a near-black page, brown-black panels) were worse. Earlier looks, all replaced: a muted
  navy-and-gold one (turned down as AI-generic), paimon.moe's purple-navy, a first game-menu "Teyvat" theme,
  Material 3 after the user's blog.
- **No icons** in page and section titles (2026-11-13). The sidebar's nested pages have **no icon and no ornament**
  (2026-11-17).
- **The overview's Wishes tab** (the user's choices on 2026-12-27, from redesign briefs other AIs wrote for them):
  compact banner type cards, 5★ pity out of the hard pity on a gauge marking soft pity, the type's table and every
  5★ moved to its history (now its Statistics tab); a row of the latest 5★; the last import's date by the UID; 6 months / 1
  year / All on the monthly chart; the wish pages named so as not to repeat the archive's ("Événement de
  personnage", not "Personnage"). The key figures stay Wishes, 5★, 4★, 50/50. Set aside from the briefs, and why: a
  dark palette of theirs (the dark theme is an open choice), icons on the figures (see above), a pity histogram (bars),
  a "luck score" (a made-up measure), Epitomized Path points (the history doesn't say which weapon was charted).
- **A banner type's history** (the user's choices the same day, from a second brief, then their ask to give the
  figures a tab of their own: Wishes, Statistics, Banners): the type at a glance under
  the title (wishes, 5★ and 4★ pity, the next 5★'s odds), the 5★ history filtered by outcome and ordered, with its
  lowest and highest pity and 50/50 runs, on thin bars marked at soft pity; banner cards that lead with their
  wishes and 5★ and list three 5★ (the rest in a dialog), "Open now" on the banner open today; the cards of one major
  version or all, in three orders. Set aside: cropping the art to its character (where the character stands varies
  from banner to banner) and moving the art's own text (the game's; the card's title is under the art, not on it).
- **The ascension planner** (the user's choices the same day, from a third brief): "Still needed" by kind, "Missing
  only", a compact view of the cards, quick goals by the sliders, paused entries, crafting from lower tiers as a
  switch, a domain's days (and a dot when open today), the weapons' type and rarity filters. Set aside: "Apply to
  the inventory" for the Battle Pass (its rewards still to come aren't in the bag; "Count in Still needed" counts
  them without writing them), Fragile Resin in the days (the resin a day is the player's to set), the weekly bosses'
  3 a week (no reliable averages to embed), groups of plans (a feature of its own).
- **The characters' pages** (the user's choices the same day, from a fourth brief): a card's ☆ and × shown on
  hover (a favourite's ★ stays), Comfortable or Compact cards, the orders by level and constellation, "Owned" and "Not
  owned" among the filters; on a character's page, its weapon picked there, "In the planner" once planned, its rows
  marked on the ascension table, the notices in the bottom right corner. Fixed with them: the weapon types' names cut
  in the filter drawer, the cards' full names on hover. Already there: the bar's one row, the owned and not owned
  sections with their counts, the drawer's "Clear all" and Done, the talents' costs at their own slider. Then, after
  trying them: a dot instead of the "New" badge, which crowded the level; on a character's page, "My character" in
  the banner (the facts on one line above it), three tabs under it (Stats, Talents, Constellations), and the
  ascension table picking the level whose cost shows beside it, in place of the level slider and its stats card.
  Turned down: four tabs ("My character" in one), two ("Stats and ascension", "Talents and constellations"), a
  shorter banner with the card under it.
- **Item cards** (characters, weapons, materials, wished items): the picture on its rarity tile (`stars_tile`:
  dark top left to light bottom right, the same in both themes), over a strip of `Palette::raised` with the name or
  count (`tile_label`). The archive's three lists share one card (`item_card`, the user's ask on 2026-11-17).
- **Buttons** are HeroGPUI's grey pills (its `Tertiary` variant: the `default` fill, the text's colour), `.primary()`
  the accent, their text medium. Pickers are buttons opening a list on HeroGPUI's popover. Fields are white with a
  hairline ring (the `field` tokens, `theme::field_shadow`), so they read on a white card and on the grey page.
  **Tabs** (`Segmented`) are HeroGPUI's: a grey pill track, the current one a white pill edged as a card. The current
  sidebar entry is on the grey fill. Dialogs are HeroGPUI's modals, white without border (`open_dialog`); the snackbar
  is a floating white surface (`theme::overlay_shadow`), in the window's bottom right corner (the user's ask on
  2026-12-27: centred, it covered the tables).
- **The window is HeroUI Pro's AppLayout with its default sidebar** (the user's ask on 2026-12-25): the sidebar along
  the window's left edge, the whole height, with a hairline at its right (`app.sidebar.edge`, HeroUI's
  `--sidebar-edge-outline`), on the surfaces' colour rather than HeroUI's page colour (the user kept the floating
  one's grey: `#18181B` dark, white light), folding to a rail of icons (`NavItem::rail`, a feature's pages in a menu beside
  its icon), its toggle in a navbar with the breadcrumbs ([pages.md](pages.md)). HeroUI's floating sidebar (a card
  8 px from the edges, 16 px corners, a border and a large shadow) was tried first and turned down the same day.
  The measures are HeroUI Pro's own, read from the CSS of its demo (the user found the first try too far off): the
  panel 240 px, its head 16 px in (a 24 px mark of the accent, the name in 14 px semibold), its entries
  12 px in and 2 px apart; an entry 36 px, 8 px of padding, a 16 px icon in the muted text colour in a 20 px box, 12 px
  from a 14 px regular label (medium when current), on the grey fill when current or hovered; a group's pages 16 px
  in with a guide of the text colour at 10%; the rail 48 px, its entries 36 px squares. The navbar 64 px, 24 px in, a
  32 px ghost toggle, 14 px medium breadcrumbs, the account's 24 px avatar in a 36 px ghost button at its right end
  (HeroUI's default AppLayout demo; the account picker was in the sidebar's head before, then at the navbar's end
  with its name, the user's choice on 2026-12-25 over the sidebar's foot). A page's title 20 px semibold, 24 px under
  the navbar.
- **Controls at 32 px**: buttons (HeroGPUI's small size, 16 px of room each side), icon buttons, pickers, fields,
  chips, segments and the pager are 32 px with 14 px text (the user's choice on 2026-11-19, over 44 px buttons and
  48 px pickers and fields, and over 40 px and 36 px; HeroUI's own are 36 px, an open choice above). The sidebar's
  entries are HeroUI's, 36 px (above). A picker's rows are 36 px.
- **Tables are HeroUI's secondary table** (the user's choice on 2026-12-25, over its default, a grey frame around a
  white body, both shown as captures), HeroGPUI's `Table` in its `Secondary` variant: in their card, the columns'
  names 12 px medium grey on a band (`band`, HeroUI's `surface-secondary`) set 8 px in, round at the top like a field
  and flush with the rows, as wide, so the two make one shape (round all over, the band met a tinted first row's
  square corners: the user chose this over a gap, the same day; HeroGPUI's band is round at both ends, so the page
  draws its own under the names, the `theme::FLUSH_TABLE` recipe leaving HeroGPUI's out), a 16 px rule between two
  names, 36 px high; 14 px rows with a hairline between two; the pager under them. The wish table is the one
  ([wishes.md](wishes.md)).
- **Corners, four kinds** (HeroUI's scale): buttons, icon buttons, chips, badges and segments are pills; fields,
  list rows and item tiles take `theme::radius` (HeroGPUI's field radius, 12 px); cards, menus, dialogs and the
  snackbar `theme::surface_radius` (its container radius, 24 px); a surface set inside another (a stat tile, a list
  in a dialog, an act of the Theater), the small item cards, the sidebar and its entries `theme::inner_radius`
  (16 px), since HeroUI rounds what is nested less than what holds it.
- **Charts**: as few bar charts as possible. Prefer areas, lines with dots, donuts.


## The theme

`crates/wish-ui/src/theme.json` holds every raw colour, light and dark; nothing else does. Each theme's `heroui`
section sets HeroGPUI's tokens (`theme.rs` passes them to its `ThemeBuilder`; a token left out keeps HeroUI's): the
page, text, muted text, border, focus, link, backdrop, the surfaces, the overlay (menus, dialogs), the segment (a
tab's), the field, and the `default`, `accent`, `success`, `warning` and `danger` roles with their hover. The pages
read them as `cx.theme().colors` (`herogpui::theme::ActiveTheme`). Each `app` section holds the roles HeroUI has no
token for, which `theme::palette(cx)` reads: `raised`, `on_raised`, `band` (a table header's), `highlight`, `hover`
(a layer of the text over what is hovered), `stripe`, `sidebar.edge`, the chart series `chart.1`–`chart.5` and
`chart.grid`, the text colours `red`, `green`, `blue`, `yellow`, `magenta`, the `shadow.*` colours of the surfaces'
edges (HeroGPUI's surface, overlay and field shadows are set to them too), `radius.inner`, the 1★–5★ tiles and the
`ramp.*` shades. The two themes are registered as HeroGPUI's `light` and `dark`, so `theme::follow_system` switches
between them with the system; the screenshot tool and the gallery set one (`theme::set_dark`).

- Rarity text colours: 5★ `#FFB13F` / `#965700`, 4★ `#D28FD6` / `#8E3F94`, 3★ `#7F9CFF` / `#2F5AD8` (dark / light),
  each at 4.5:1 or more on the cards and the grey fills (checked again on 2026-12-25); always beside the written
  rarity ("5★"), never the only cue.
- Keep text contrast at 4.5:1. When surfaces change, rerun the dataviz validator on the chart colours and the
  `ramp.*` shades (done for these surfaces on 2026-12-25: all pass, 7, 5 and 4 steps).
- `theme.rs` registers Inter 4.1 (`crates/wish-ui/fonts/`, SIL OFL): its Regular, Medium, SemiBold, Bold and Black,
  each a static font taken out of the release's `Inter.ttc` collection (fontTools' `TTCollection`), since GPUI
  can't vary a variable font's weight and the default font lacks bold and black. The window's `Root` sets it.
- A component's look shared by every instance goes on HeroGPUI's theme (`ThemeBuilder::components`, named recipes),
  not on each call site: `theme::FLUSH_TABLE` is the wish table's.

## Components

`crates/wish-ui/src/components/`. Each keeps HeroGPUI's control (its keyboard, focus ring, roles and size) behind the
builders the pages have always used, with the app's sizes and colours: **the app never names HeroGPUI's `Button`,
`Input`, `Select`, `Modal`, `Tabs`, `Pagination`, `Switch`, `Slider`, `RadioGroup`, `Tooltip`, `Spinner`, `Link`,
`ProgressBar` or `Icon`** (`crates/wish-app/tests/buttons.rs` checks): a HeroGPUI release that renames a builder then
changes `wish-ui` only. What `wish-ui` has no stand-in for, the app takes from HeroGPUI itself: the theme's tokens, a
`Popover` (the account menu, the folded sidebar's menus), the `Table` (the wish table), a `Scrollbar`.

| Need | Use | Not |
| --- | --- | --- |
| a button | `button(id)` (+ `.primary()`, `.danger()`, `.outline()`, `.small()`, `.label()`, `.icon()`, `.tooltip()`) | HeroGPUI's `Button` |
| a button without fill | `.quiet(cx)`; on a surface of its own `.quiet_in(text, cx)`; its own colours `.colors(fill, text, hover)` | |
| an icon-only button | `icon_button` (with an accessibility label, shown as its tooltip) | |
| a disabled button | `.unavailable(bool)`: dimmed, the arrow cursor | |
| a choice in a list | `picker` with a `PickerState` (search for long lists, Up/Down/Enter), on HeroGPUI's popover | HeroGPUI's `Select` |
| actions on one thing ("Move earlier") | `menu_button` with a `PickerState::actions`: the picker's list behind an icon button | |
| a text field | `input(&state, cx)` with a `wish_ui::InputState` (it emits `InputEvent::Change` and `PressEnter`) | HeroGPUI's `Input` and its state |
| a few views or values, one on | `Segmented` (HeroGPUI's tabs) | |
| an on/off filter | `filter_chip` | |
| pages of a table | `Pager` (HeroGPUI's pagination) | |
| an on/off setting, a range, a choice of one | `Switch`, `Slider` with a `SliderState` (it emits `SliderEvent::Change` and `Release`), `RadioGroup` | |
| work under way | `spinner()`, `progress(id, percent, label)` | |
| a tooltip on any element | `.tooltip(\|window, cx\| Tooltip::new(text).build(window, cx))` (a button: `.tooltip(text)`) | |
| a link to a web page | `Link` | |
| a form's fields | `v_form()`, `field().label(…).description(…)` | |
| a dialog | `open_dialog(window, cx, …)`: a HeroGPUI modal over the page, from the window's `Root` | HeroGPUI's `Modal` drawn by a page |
| a dialog's buttons | `dialog_footer(button(…).primary())` (Cancel, then the action, which runs `on_ok`), `dialog_close_footer` | |
| a dialog the player types in | `form_dialog(dialog)`: a click outside doesn't close it | a dialog that loses a form on a stray click |
| asking before removing or replacing data | `confirm_destructive(…)`: Enter keeps the data | an action in `on_ok` (Enter would run it) |
| the window | a `Root` (`open_window`, or `Root::new` with `.on_window_action` for the menus' commands): the page, the base text style, the dialogs | a window without `Root`, where dialogs can't open |
| a page's frame | `PageFrame` (`.max_width` centres it in a column, `.summary` a row of figures under the title) | |
| a surface and its title | `card`, `card_title` | a border: the card's edge is `theme::surface_shadow` |
| a surface inside a card or a dialog | the grey fill (`colors.default.color`) and `theme::inner_radius` | `theme::surface_radius`, as round as what holds it |
| an account's mark | `avatar(name, picture, size, cx)`: the player's profile picture in a circle, else the initial on the accent, a person for a name that starts with no letter (an account named after its UID) | |
| a sidebar entry, a feature's group | `NavItem` (`nested` for a feature's pages, `.rail(true)` in the folded sidebar), `NavGroup` | |
| a material and its count | `MaterialTile` (`.done`, `bare`, `.crafted(n)`, `.open_today` for a domain open today) | |
| an item's icon on its tile | `item_tile` | |
| figures | `stat`, `stat_tile`, `big_number`, `stat_label` | |
| where pity stands | `pity_gauge`: a bar out of the hard pity in a rarity's colour, a mark and its number at soft pity, explained on hover (HeroGPUI's `Meter` fills only in the theme's roles) | a progress bar |
| pity on a line among many | `pity_bar`: the same, 4 px, the mark without its number | |
| wished items in a dialog | `open_pull_list` with `PullLine`s: picture, name and detail, pity, outcome, date | |
| a panel of options over the page (the archive's filters, the Battle Pass) | `Drawer` with a `DrawerState`: slides in from the right, Escape, the cross or the veil close it; no motion when the system asks for less | |
| a share of a whole (rarities, constellations) | `Donut` with `DonutSlice`s: the ring, the total in its hole, each slice's count and share beside it | a bar chart |
| labels | `badge`, `outcome_badge` | |
| game text with highlighted terms | `rich_text` (`**…**` turns semibold) | |
| a message about background work | `snackbar` (drawn by the app's notices) | |
| a scrolling column | `.overflow_y_scrollbar()` (`ScrollExt`) | |

**Everything clickable shows the pointing hand**: HeroGPUI's controls take its `cursor_interactive` (the hand),
and an unavailable one the arrow. Anything else clickable (a `div` with `on_click`) takes `.cursor_pointer()`
itself.

## Interaction and accessibility

GPUI here has a screen reader bridge (AccessKit) and HeroGPUI's controls carry React Aria's roles, labels and
keyboard handling; what the app builds itself must keep up. These rules come from the web's own (the
`modern-web-guidance` guides on dialogs, sortable tables, drag and drop, toasts, motion, tooltips), which carry over
to a GPUI window.

- **Everything a click does, the keyboard does too.** A `button` is focusable and answers Enter and Space; a `div`
  with `on_click` is mouse-only and invisible to a screen reader. Build clickable things on `button` (as `item_card`
  does) and give an icon-only one an `accessibility_label`. A pointer gesture gets a keyboard way: the planner's
  cards are dragged by their picture and name, and moved by their grip's menu (`menu_button`). Tab moves the focus
  (HeroGPUI's `app_focus_root`, in `Root`).
- **What a tooltip says is not only in the tooltip.** A tooltip shows on hover; put the same words in the control's
  accessible label, or on the page. Truncated text needs a way to read it whole (a tooltip at least).
- **Dialogs.** Every dialog has a title. One the player types in is a `form_dialog`: Escape and Cancel close it, a
  click beside it doesn't. One that removes or replaces data goes through `confirm_destructive`: Enter only closes
  it, since Enter runs a dialog's `on_ok` (`Root` binds it). Previews and lists close on a click outside. `Root`
  returns the focus to what had it before the dialog opened.
- **Notices** never hold the only copy of a piece of information (the page shows what a write did, or undid), take
  no focus, and a failure stays until closed.
- **Motion.** HeroGPUI's transitions follow the system's "reduce motion" setting (`cx.reduce_motion()`); an
  animation the app makes with `with_animation` must check it too, and end in the same final state without it.
- **Sorting** sorts the values, not the text shown (a pity, a time); a column keeps its name, and the arrow says the
  direction.
- **Targets** are at least 24 px, and colour is never the only cue (a rarity is written "5★" beside its colour).
- **Times** are the game's wall clock with the server's fixed offset (the servers keep no daylight saving time): a
  deliberate difference from the web's advice to name IANA time zones.

## Charts

- `chart.rs` draws them (HeroGPUI has none): `AreaChart` (overlaid areas, the first series underneath), `LineChart`
  (`.dot()` marks each point) and `PieChart` (a donut), on GPUI's canvas, with the builders GPUI Kit's charts had.
  2 px lines, 8 px dots ringed with the card's colour, hairline grid lines, muted 12 px axis labels; hovering shows a
  guide and the values in a tooltip on the floating surface. Straight lines, no animation.
- Series colours come from `theme::rarity_chart` (`chart.2`/`.3`/`.4` in `theme.json`, validated with the dataviz
  script against both card surfaces), not the text colours of `theme::rarity`. `chart.2` (`#4E7CFF`) passes on both
  surfaces.
- `axis.rs` picks tick counts and axis tops so a counting chart's ticks stay whole (the charts space ticks evenly
  over the axis, so a maximum of 5 would label 1.25 as "1").
- An ordered set (constellations, levels, talent levels) takes one hue's shades, `theme::rarity_ramp`: seven
  shades of each rarity's chart colour per theme (`ramp.*` in `theme.json`), evenly spaced in OKLCH lightness, the
  faintest at 2:1 against the card, the most the strongest. They pass the dataviz validator's `--ordinal` checks
  for 7, 5 and 4 steps; a ramp of fewer steps picks among them. A shade by opacity fails it (too close, too faint).
- `legend` names a chart's series; `pity_chart` (each 5★'s pity as a line of dots with the average dashed) is shared
  by the Overview and the history page.
- Give a chart card a definite height and its chart `flex_1().min_h_0()`, never a `min_h` larger than its row.

## Formatting and icons

- `format.rs`: numbers, sizes, dates, quotes, servers, weekdays, `capitalize`, the game's fixed terms, in the
  current language ([i18n.md](i18n.md)).
- `assets.rs`: `IconName`, the Lucide icons the pages use, copied into `crates/wish-ui/icons/` (Lucide 1.43.0, ISC,
  its licence beside them: HeroGPUI's own Lucide set lacks some of them), drawn by `Icon` (16 px, in the text's
  colour); `UiAssets` serves them, then HeroGPUI's assets; `pool_icon`. Add an icon by copying its SVG there and
  naming it in `icons!`.
- HeroGPUI's own texts (a dialog's close button, the pagination's page names) follow the app's language
  (`wish_ui::set_language`, from `wish_app::init` and a change of setting).

## Seeing it

`cargo run -p wish-ui --example gallery -- <out-dir>` renders every component offscreen, light and dark. The app's
pages: the screenshot tool ([testing.md](testing.md)).

Before UI work, read HeroGPUI's skill (`.claude/skills/herogpui`, a git-ignored copy of its repository's
`skills/herogpui`; its API reference `llms.txt` in its repository)
and the GPUI Kit design guides (`gpui-kit-design-guides`: desktop rules that hold on any GPUI toolkit). HeroGPUI's
sources are in `~/.cargo/registry/src/index.crates.io-*/herogpui-components-0.17.1`.
