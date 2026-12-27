# The wish counter: a banner type's history, as a table and as banners,
# its charts, and counting wishes by hand.

history-title = History
history-mode-wishes = Wishes
history-mode-stats = Statistics
history-mode-banners = Banners
history-show-rarity = Show the { $stars }★ wishes
history-hide-rarity = Hide the { $stars }★ wishes
history-table-label = { $title } wishes
history-unknown-item = Unknown

## The table

history-col-item = Item
history-col-type = Type
history-col-pity = Pity
history-col-rate-up = Rate-up
history-col-banner = Banner
history-col-time = Time
history-character = Character
history-weapon = Weapon
history-no-match = No wishes match the selected rarities
history-rows-per-page = Rows per page
history-shown = { $first }–{ $last } of { $total }
history-none = No wishes
history-wish-count = { $count ->
        [one] { $count } wish
       *[other] { $count } wishes
    }
# Under the title, the banner type at a glance.
history-five-pity-label = 5★ pity
history-four-pity-label = 4★ pity
history-pity-of = { $pity } / { $hard }
history-next-five-label = Next 5★
history-guaranteed = Guaranteed

## Charts

history-by-rarity = By rarity
# Under the donut's total.
history-wishes-word = { $count ->
        [one] wish
       *[other] wishes
    }
history-wishes = Wishes
history-per-banner = Wishes per banner
history-banner-tooltip = { $total } · { $five } × 5★ · { $four } × 4★

## Banners

history-five-history = 5★ history
history-pity-out-of = pity out of { $cap }
history-no-five-on-banner = No 5★ on this banner.
history-in-figures = In figures
history-primogem-count = { $count } primogems
history-total = Total
history-share = Share
history-average = Avg. pity
# A row of the 5★/4★ table: "Won 50/50" or "Won 75/25".
history-won-odds = Won { $odds }
# The 5★ history: which outcomes, in what order, at a glance.
history-five-all = All
history-five-won = Won
history-five-lost = Lost
history-five-guaranteed = Guaranteed
history-five-order = Order of the 5★
history-sort-newest = Newest first
history-sort-oldest = Oldest first
history-sort-lowest-pity = Lowest pity
history-sort-highest-pity = Highest pity
history-sort-name = Name
history-lowest-pity = Lowest pity
history-highest-pity = Highest pity
history-win-streak = { $odds } won in a row
history-win-record = Most { $odds } won in a row
history-five-none-match = No 5★ match.
# The banner cards.
history-banners-title = { $count ->
        [one] { $count } banner
       *[other] { $count } banners
    }
history-banner-version = Version of the banners
history-banner-order = Order of the banners
history-all-versions = All versions
history-version = Version { $major }.x
history-banner-sort-newest = Newest first
history-banner-sort-wishes = Most wishes
history-banner-sort-pity = Lowest 5★ pity
history-open-now = Open now
history-five-count = { $count } × 5★
history-banner-secondary = { $primogems } primogems · { $four } × 4★
history-more-fives = + { $count } more
history-banner-fives = { $count } × 5★ on this banner, in the order wished.

## Counting by hand

history-save-failed = Couldn’t save the wish
history-add-title = Add a 4★ or 5★ to { $pool }
history-add = Add
history-delete-title = Delete { $what } of { $time }?
history-delete-the-wish = the { $stars }★ wish
history-delete-help = It was entered by hand. A backup is taken first.
history-delete-button = Delete wish
history-delete-failed = Couldn’t delete the wish
history-deleted = Wish deleted.
history-pity-placeholder = Counted from earlier wishes
history-choose-item-error = Choose the item you got.
history-pity-error = Pity is a whole number from 1 to { $most }. Leave it empty to count it.
history-item = Item
history-choose-item = Choose an item
history-pity = Pity
history-pity-help = Leave empty to count it from the wishes before it.
history-item-character = { $name } · { $stars }★ character
history-item-weapon = { $name } · { $stars }★ weapon
history-item-other = { $name } · { $stars }★ item
history-add-three = Add { $count ->
        [one] { $count } 3★ wish
       *[other] { $count } 3★ wishes
    } made now
history-add-item = Add 4★ or 5★…
history-delete = Delete…
history-delete-tooltip = Delete the selected wish you entered by hand
