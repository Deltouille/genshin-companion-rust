# `wish-ui`: the design system

`crates/wish-ui` is the shared layer (like shadcn's `ui/`): the theme, the typeface, icons, formatting, and the
components every page uses. It depends on GPUI Kit and on `wish-core`'s types only, never on app state: components
take plain data and render it. A piece used by two pages or more goes here; one used by a single page stays in its
feature.

## The look, and the user's choices

**Ask the user which point to change before reworking the look.** These choices were made from screenshots, and
several alternatives were turned down.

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
- **Item cards** (characters, weapons, materials, wished items): the picture on its rarity tile (`stars_tile`:
  dark top left to light bottom right, the same in both themes), over a strip of `Palette::raised` with the name or
  count (`tile_label`). The archive's three lists share one card (`item_card`, the user's ask on 2026-11-17).
- **Buttons** are grey pills (`button.*` tokens), `.primary()` the accent, their text medium. Pickers are buttons
  opening a list on the popover surface. Fields are white with a hairline ring (`Palette::field`,
  `theme::field_shadow`), so they read on a white card and on the grey page. **Tabs** (`Segmented`) are HeroUI's: a
  grey pill track, the current one a white pill edged as a card. The current sidebar entry is a white panel edged the
  same way. Dialogs are white without border (`open_dialog`); the snackbar is a floating white surface
  (`theme::overlay_shadow`).
- **The window is HeroUI Pro's AppLayout with its default sidebar** (the user's ask on 2026-12-25): the sidebar along
  the window's left edge, the whole height, with a hairline at its right (`sidebar.border`, HeroUI's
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
- **Controls at the kit's medium size**: buttons, icon buttons, pickers and their rows, fields, chips, segments and the
  pager are 32 px with 14 px text (the user's choice on 2026-11-19, over 44 px buttons and 48 px pickers and fields,
  and over 40 px and 36 px). The sidebar's entries are HeroUI's, 36 px (above). A picker's rows are 36 px.
- **Tables are HeroUI's secondary table** (the user's choice on 2026-12-25, over its default, a grey frame around a
  white body, both shown as captures): in their card, the columns' names 12 px medium grey on a band (`band`, HeroUI's
  `surface-secondary`) set 8 px in, round at the top like a field and flush with the rows, as wide, so the two make
  one shape (round all over, the band met a tinted first row's square corners: the user chose this over a gap, the
  same day), a 16 px rule between two names, 36 px high; 14 px rows with a hairline between two; the pager under them.
  The wish table is the one ([wishes.md](wishes.md)).
- **Corners, four kinds** (HeroUI's scale): buttons, icon buttons, chips, badges and segments are pills; fields,
  list rows and item tiles take the theme's `radius` (12 px); cards, menus, dialogs and the snackbar `radius.lg`
  (24 px); a surface set inside another (a stat tile, a list in a dialog, an act of the Theater), the small item cards,
  the sidebar and its entries `theme::inner_radius` (16 px), since HeroUI rounds what is nested less than what holds
  it.
- **Charts**: as few bar charts as possible. Prefer areas, lines with dots, donuts.

## The theme

`crates/wish-ui/src/theme.json` holds every raw colour, light and dark; nothing else does. The kit's tokens are
there (with `radius` and `radius.lg`), and the app's own roles are each theme's `app` section, which the kit ignores
and `theme::palette(cx)` reads: `raised`, `on_raised` and `highlight`, `band` (a table header's), `field`, the
`shadow.*` colours of the surfaces' edges, `radius.inner`, the 1★–5★ tiles and the `ramp.*` shades. `accent` is
the hover state layer, drawn over a surface rather than in its place. The tables' backgrounds are transparent: a
table shows its card through, so its header never squares the card's rounded corners; the wish table's delegate
draws its header's band itself.

- Rarity text colours: 5★ `#FFB13F` / `#965700`, 4★ `#D28FD6` / `#8E3F94`, 3★ `#7F9CFF` / `#2F5AD8` (dark / light),
  each at 4.5:1 or more on the cards and the grey fills (checked again on 2026-12-25); always beside the written rarity ("5★"), never the only cue.
- Keep text contrast at 4.5:1. When surfaces change, rerun the dataviz validator on the chart colours and the
  `ramp.*` shades (done for these surfaces on 2026-12-25: all pass, 7, 5 and 4 steps).
- `theme.rs` registers Inter 4.1 (`crates/wish-ui/fonts/`, SIL OFL): its Regular, Medium, SemiBold, Bold and Black,
  each a static font taken out of the release's `Inter.ttc` collection (fontTools' `TTCollection`), since GPUI
  can't vary a variable font's weight and the default font lacks bold and black. `follow_system` switches with the
  system's light or dark.

## Components

`crates/wish-ui/src/components/`. They keep the kit's controls, their keyboard and their size, and give them the
app's corners, weights, colours and pointing hand: **never use `Button::new`, `Select::new`, `Input::new`, or the
kit's `Pagination`, `ButtonGroup` and `Toggle` directly in the app.** Size a control through the kit's `Size`
(`.small()`…), which changes its text, icon and padding with it, rather than a height of its own.

| Need | Use | Not |
| --- | --- | --- |
| a button | `button(id)` (+ `.primary()`, `.danger()`, `.label()`, `.icon()`) | `Button::new` |
| a button without fill | `.quiet(cx)` (`ButtonExt`); on the sidebar `.quiet_in(text, cx)` | the kit's `.ghost()`, which presses with the filled buttons' colour |
| an icon-only button | `icon_button` (with an accessibility label and a tooltip) | |
| a button the kit builds itself (a dialog's close) | `button_style(…)` | |
| a disabled button | `.unavailable(bool)` (`ButtonExt`): it also gives the arrow back | the kit's `.disabled(…)` |
| a choice in a list | `picker` with a `PickerState` (search for long lists, Up/Down/Enter) | the kit's `Select` |
| actions on one thing ("Move earlier") | `menu_button` with a `PickerState::actions`: the picker's list behind an icon button | the kit's `DropdownMenu` |
| a text field | `input(&state, cx)` | `Input::new` |
| a few views or values, one on | `Segmented` | `TabBar`, `ButtonGroup`, `Toggle` |
| an on/off filter | `filter_chip` | `Toggle` |
| pages of a table | `Pager` | `Pagination` |
| a dialog | `open_dialog(window, cx, …)`: white, without border | the kit's `window.open_dialog`, which paints it with the page's colour and a border (`crates/wish-app/tests/buttons.rs` checks) |
| a dialog's buttons | `dialog_footer(button(…).primary())`, `dialog_close_footer` | the kit's built-in OK/Cancel |
| a dialog the player types in | `form_dialog(dialog)`: a click outside doesn't close it | a dialog that loses a form on a stray click |
| asking before removing or replacing data | `confirm_destructive(…)`: Cancel focused, Enter keeps the data | an alert with the action in `on_ok` (Enter would run it) |
| a page's frame | `PageFrame` (`.max_width` centres it in a column) | |
| a surface and its title | `card`, `card_title` | a border: the card's edge is `theme::surface_shadow` |
| a surface inside a card or a dialog | the theme's grey fill (`muted`) and `theme::inner_radius` | `radius.lg`, as round as what holds it |
| an account's mark | `avatar(name, picture, size, cx)`: the player's profile picture in a circle, else the initial on the accent, a person for a name that starts with no letter (an account named after its UID) | |
| a sidebar entry, a feature's group | `NavItem` (`nested` for a feature's pages, `.rail(true)` in the folded sidebar), `NavGroup` | the kit's `SidebarMenuItem` (28 px) |
| a material and its count | `MaterialTile` (`.done`, `bare`, `.crafted(n)`) | |
| an item's icon on its tile | `item_tile` | |
| figures | `stat`, `stat_tile`, `big_number`, `stat_label` | |
| a panel of options over the page (the archive's filters, the Battle Pass) | `Drawer` with a `DrawerState`: slides in from the right, Escape, the cross or the veil close it; no motion when the system asks for less | the kit's `Sheet`, which has no exit animation |
| a share of a whole (rarities, constellations) | `Donut` with `DonutSlice`s: the ring, the total in its hole, each slice's count and share beside it | a bar chart |
| labels | `badge`, `outcome_badge` | |
| game text with highlighted terms | `rich_text` (`**…**` turns semibold) | |
| a message about background work | `snackbar` (drawn by the app's notices) | `window.push_notification` |

**Everything clickable shows the pointing hand.** These helpers do it, since the kit gives every button but a link
the arrow. Anything else clickable (a `div` with `on_click`, a kit `Slider` or `Switch`) takes `.cursor_pointer()`
itself; a button that does nothing (the current tab) takes `.cursor_default()`.

## Interaction and accessibility

GPUI here has a screen reader bridge (AccessKit) and GPUI Kit's controls carry roles, labels and keyboard handling;
what the app builds itself must keep up. These rules come from the web's own (the `modern-web-guidance` guides on
dialogs, sortable tables, drag and drop, toasts, motion, tooltips), which carry over to a GPUI window.

- **Everything a click does, the keyboard does too.** A kit `Button` is focusable and answers Enter and Space; a
  `div` with `on_click` is mouse-only and invisible to a screen reader. Build clickable things on `Button` (as
  `item_card` does) and give an icon-only one an `accessibility_label`. A pointer gesture gets a keyboard way: the
  planner's cards are dragged by their picture and name, and moved by their grip's menu (`menu_button`).
- **What a tooltip says is not only in the tooltip.** A tooltip shows on hover; put the same words in the control's
  accessible label, or on the page. Truncated text needs a way to read it whole (a tooltip at least).
- **Dialogs.** Every dialog has a title. One the player types in is a `form_dialog`: Escape and Cancel close it,
  a click beside it doesn't. One that removes or replaces data goes through
  `confirm_destructive`: Cancel has the focus, and Enter only closes it, since GPUI Kit binds Enter to a dialog's
  Confirm. Previews and lists keep the kit's default (a click outside closes them). The kit returns the focus to
  what opened the dialog.
- **Notices** never hold the only copy of a piece of information (the page shows what a write did, or undid), take
  no focus, and a failure stays until closed.
- **Motion.** GPUI Kit's transitions follow the system's "reduce motion" setting (`cx.reduce_motion()`); an
  animation the app makes with `with_animation` must check it too, and end in the same final state without it.
- **Sorting** sorts the values, not the text shown (a pity, a time); a column keeps its name, and the arrow says the
  direction.
- **Targets** are at least 24 px, and colour is never the only cue (a rarity is written "5★" beside its colour).
- **Times** are the game's wall clock with the server's fixed offset (the servers keep no daylight saving time): a
  deliberate difference from the web's advice to name IANA time zones.

## Charts

- Series colours come from `theme::rarity_chart` (`chart.2`/`.3`/`.4` in `theme.json`, validated with the dataviz
  script against both card surfaces), not the text colours of `theme::rarity`. `theme.chart_2` (`#4E7CFF`) passes on
  both surfaces.
- `axis.rs` picks tick counts and axis tops so a counting chart's ticks stay whole (the kit spaces ticks evenly from
  zero, so a maximum of 5 would label 1.25 as "1").
- An ordered set (constellations, levels, talent levels) takes one hue's shades, `theme::rarity_ramp`: seven
  shades of each rarity's chart colour per theme (`ramp.*` in `theme.json`), evenly spaced in OKLCH lightness, the
  faintest at 2:1 against the card, the most the strongest. They pass the dataviz validator's `--ordinal` checks
  for 7, 5 and 4 steps; a ramp of fewer steps picks among them. A shade by opacity fails it (too close, too faint).
- `legend` names a chart's series; `pity_chart` (each 5★'s pity as a line of dots with the average dashed) is shared
  by the Overview and the history page.
- Give a chart card a definite height and its chart `flex_1().min_h_0()`, never a `min_h` larger than its row.
  Offscreen captures need `.appear(false)` or charts draw empty.

## Formatting and icons

- `format.rs`: numbers, sizes, dates, quotes, servers, weekdays, `capitalize`, the game's fixed terms, in the
  current language ([i18n.md](i18n.md)).
- `assets.rs`: `UiAssets`, GPUI Kit's component icons plus the Lucide icons listed in `icon_assets!` (only those are
  compiled in); `pool_icon`. Only the icons in `gpui-kit-assets`' `default-icons.txt` are bundled (there is no
  `trash`; `delete` is a backspace glyph): add others to `icon_assets!` and use them as
  `gpui_kit::assets::IconName::…`. Lucide's licence is in the third-party licences file.

## Seeing it

`cargo run -p wish-ui --example gallery -- <out-dir>` renders every component offscreen, light and dark. The app's
pages: the screenshot tool ([testing.md](testing.md)).

Before UI work, read the GPUI Kit skills' guides (`gpui-kit-design-guides`, and the Coding Guides in `gpui-kit`).
