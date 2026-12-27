# The overview, the app's home: the account in figures, a tab each for its
# wishes, characters and weapons.

overview-title = Overview
overview-uid = UID { $uid }
# Under the account's name: when its wishes were last imported, from the game or a file.
overview-uid-imported = UID { $uid } · last import { $date }
overview-imported = Last import { $date }
overview-no-wishes = No wishes yet
overview-no-wishes-help = Import your wish history from the game, or your paimon.moe data: in paimon.moe, open Settings and choose Export, or download the save file from your Google Drive. Import both to keep the history paimon.moe holds from before the game’s last six months.
overview-no-wishes-manual = Or open a banner in the sidebar to count your wishes by hand.
# Under a figure: "of 97", what it is counted against.
overview-of = of { $total }

## Characters tab

overview-no-characters = No characters yet
overview-no-characters-help = Sync them from HoYoLAB, or mark the characters you have in the archive: they are counted here, by rarity, element, weapon and constellation.
overview-open-characters = Open the characters
overview-characters = Characters
overview-level = Level { $level }
overview-crowns = { $count ->
        [one] { $count } talent
       *[other] { $count } talents
    } at level { $level }
overview-by-element = By element
overview-by-weapon = By weapon
overview-by-region = By region
# The characters the game data gives no region: the Traveler, Aloy.
overview-region-none = No region
overview-by-version = Characters by version
overview-released = Released
overview-owned = Owned
overview-version = Version { $version }
overview-five-constellations = 5★ constellations
overview-four-constellations = 4★ constellations
overview-levels = Levels
overview-talents = Talents
# In a donut's hole, under the count.
overview-characters-word = { $count ->
        [one] character
       *[other] characters
    }
overview-talents-word = { $count ->
        [one] talent
       *[other] talents
    }
overview-talent-averages = Average: { NUMBER($normal, maximumFractionDigits: 1) } normal attack, { NUMBER($skill, maximumFractionDigits: 1) } skill, { NUMBER($burst, maximumFractionDigits: 1) } burst
overview-invested = Resources invested
overview-invested-help = What raising your characters to where they are cost, from level 1 with every talent at 1, and the resin that takes on average.
overview-invested-levels = For the levels
overview-invested-talents = For the talents
overview-talent-books = Talent books
overview-every-tier = Every tier together
overview-weekly-materials = Weekly boss materials
overview-resin = Resin

## Weapons tab

overview-no-weapons = No weapons yet
overview-no-weapons-help = Mark the weapons you have in the archive, or sync them from HoYoLAB with the characters holding them: they are counted here, by rarity and type.
overview-open-weapons = Open the weapons
overview-weapons = Weapons
overview-refined-fully = Refined to R5
overview-copies-held = { $held } of { $copies ->
        [one] { $copies } copy
       *[other] { $copies } copies
    } held
overview-by-type = By type
overview-five-star-weapons = 5★ weapons
overview-four-star-weapons = 4★ weapons
overview-lesser-weapons = And { $count ->
        [one] { $count } weapon
       *[other] { $count } weapons
    } of 3★ or less, in the archive.
overview-copies = { $count } copies

## Wishes tab

overview-wishes = Wishes
overview-primogems = { $count } primogems
overview-average-pity = Average pity { $pity }
overview-none-yet = None yet
overview-rate-won = 50/50 won
overview-won-lost = { $won } won · { $lost } lost
overview-guaranteed = Guaranteed
overview-five-pity = 5★ pity
overview-four-pity = 4★ pity
# The chevron of a banner type's card: its history page, on the banner view.
overview-details = { $pool } in detail
# After the 5★ pity in large: out of the wish that guarantees one.
overview-out-of = / { $cap }
overview-pity-of = { $pity } / { $cap }
overview-five-summary = { $count } · average pity { $pity }
overview-latest = Latest
overview-latest-five = { $name } · pity { $pity }
overview-wish-count = { $count ->
        [one] { $count } wish
       *[other] { $count } wishes
    }
overview-outside-banners = { $count ->
        [one] { $count } wish falls
       *[other] { $count } wishes fall
    } outside every banner this version knows: update the app.
overview-unknown-items = { $count ->
        [one] { $count } wish has
       *[other] { $count } wishes have
    } an item this version doesn’t know.
overview-manual-counters = Counters typed by hand in paimon.moe.
overview-no-five = No 5★ yet.
overview-latest-fives = Latest 5★
overview-see-all = See all
overview-pity = Pity { $pity }
overview-all-fives = Every 5★
overview-all-fives-help = { $count } × 5★ over every banner type, the latest first.
overview-period-half-year = 6 months
overview-period-year = 1 year
overview-period-all = All
overview-no-wishes-in-period = No wishes in this period.
overview-per-month = Wishes per month
overview-one-month = All { $count ->
        [one] { $count } wish so far was
       *[other] { $count } wishes so far were
    } made in { $month }: { $four } × 4★, { $five } × 5★.
overview-month-wishes = { $count } ({ $primogems } primogems)
