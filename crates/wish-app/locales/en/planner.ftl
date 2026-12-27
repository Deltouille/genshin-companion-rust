# The ascension planner: the plan's cards, what it still needs, adding a
# character, a weapon or a custom one, the inventory and the resin estimate.

planner-title = Ascension planner
planner-subtitle = What raising your characters and weapons costs
planner-add-character = Add a character…
planner-add-weapon = Add a weapon…
planner-custom = Custom…
planner-custom-tooltip = For a character or a weapon the game data does not have yet: a name and its materials
planner-empty = Nothing planned yet
planner-empty-help = Add a character or a weapon to see what raising it costs, or a custom one the game data does not have yet.
planner-not-saved = The plan was not saved
planner-remove-title = Remove { $name } from the plan?
planner-remove-help = Its goal is forgotten. A backup is taken first.
planner-remove = Remove
planner-remove-tooltip = Remove { $name } from the plan
planner-edit = Edit { $name }
planner-drag = Drag to change the order: the first characters take from your inventory first
planner-move-menu = Move { $name } in the plan
planner-move-start = Move to the start
planner-move-earlier = Move one place earlier
planner-move-later = Move one place later
planner-move-end = Move to the end

## A card

planner-level = Level
planner-level-of = { $name }’s level
planner-talent-of = { $name }’s { $talent }
planner-normal-attack = Normal Attack
planner-elemental-skill = Elemental Skill
planner-elemental-burst = Elemental Burst
planner-character-gone = This character is no longer in the game data.
planner-weapon-gone = This weapon is no longer in the game data.
planner-custom-character = Custom character · { $stars }★
planner-custom-weapon = Custom weapon · { $stars }★
planner-custom-entry = Custom entry
planner-nothing-to-spend = Nothing to spend.

## A material's tooltip

planner-tip-covered = { $name }: { $need } needed, covered by your inventory
planner-tip-partly = { $name }: { $need } needed, { $lack } still to get
planner-tip-needed = { $name }: { $need } needed
planner-tip-plan = { $name }: { $need } for the whole plan, { $owned } owned, { $lack } still to get
planner-tip-plan-pass = { $name }: { $need } for the whole plan, { $owned } owned, { $pass } from the Battle Pass, { $lack } still to get
planner-tip-crafted = { $tip }; { $crafted } crafted from the tiers below
planner-tip-unknown = { $tip } (not in the game data)
# A talent book or weapon material: the days its domain gives it.
planner-tip-domain = { $tip } · domain on { $days }
planner-tip-domain-today = { $tip } · domain on { $days }, open today

## Still needed

planner-still-needed = Still needed
planner-entries = { $count ->
        [one] { $count } entry
       *[other] { $count } entries
    }

## Adding a character or a weapon

planner-search-character = Search a character
planner-search-weapon = Search a weapon
planner-owned-level = Lv. { $level } · C{ $constellation }
planner-planned = Planned
planner-owned = Owned
planner-not-owned = Not owned
planner-every-weapon = Every weapon
planner-section-count = { $title } · { $count }
planner-no-match = Nothing matches this search.
planner-add-character-title = Add a character
planner-add-weapon-title = Add a weapon

## A custom character or weapon

planner-name = Name
planner-search = Search…
planner-type-name = Not listed? Type its name
planner-type-name-first = Type the material’s name first.
planner-name-character = Give the character a name.
planner-name-weapon = Give the weapon a name.
# Something the form still lacks, by role.
planner-choose-its = { $role ->
        [common] Choose its common drop.
        [local-specialty] Choose its local specialty.
        [boss-material] Choose its boss material.
        [elemental-gem] Choose its elemental gem.
        [talent-book] Choose its talent book.
        [weekly-material] Choose its weekly material.
        [weapon-material] Choose its weapon material.
       *[elite-drop] Choose its elite drop.
    }
# The title of a role's choice.
planner-choose-the = { $role ->
        [common] Choose the common drop
        [local-specialty] Choose the local specialty
        [boss-material] Choose the boss material
        [elemental-gem] Choose the elemental gem
        [talent-book] Choose the talent book
        [weekly-material] Choose the weekly material
        [weapon-material] Choose the weapon material
       *[elite-drop] Choose the elite drop
    }
planner-character = Character
planner-weapon = Weapon
planner-choose = Choose…
planner-stars = Stars
planner-back = Back
planner-nothing-in-data = Nothing in the game data matches.
planner-use-name = Use this name
planner-edit-weapon-title = Edit the custom weapon
planner-edit-character-title = Edit the custom character
planner-add-custom-title = Add a custom character or weapon
planner-save = Save
planner-add = Add

## The inventory

planner-inventory = Inventory
planner-change-hint = +60,000 or -20
planner-fewer-than-none = You can’t have fewer than none.
planner-whole-numbers = Type whole numbers, such as 360,000 or -20.
planner-nothing-still-needed = nothing still needed
planner-n-still-needed = { $count } still needed
planner-plan-needs-line = The plan needs { $count }, { $still }
planner-you-have = You have
planner-add-or-subtract = Add or subtract
planner-ley-line = Add a ley line (+{ $mora })
planner-exp = { $exp } EXP
# EXP books: "4 Adventurer’s Experience or 20 Wanderer’s Advice do a Hero’s Wit’s work."
planner-exp-note = Each counts for its EXP: { $others } do a { $top }’s work.
planner-or = { $first } or { $second }
planner-craft-note = What a tier lacks is crafted from the spare of the tiers below, three for one: what is still needed is what is left to farm.
planner-plan-needs = The plan needs
planner-crafted = Crafted

## The resin estimate

planner-days = { NUMBER($days, minimumFractionDigits: 1, maximumFractionDigits: 1) } { $days ->
        [one] day
       *[other] days
    }
planner-runs = { $count ->
        [one] { $count } run
       *[other] { $count } runs
    }
planner-resin-source = { $source }: { $runs }, { $resin } resin
planner-resin = ~{ $resin } resin
planner-resin-days = · ~{ $days }
planner-resin-count = { $resin } resin
planner-resin-options = Resin options…
planner-resin-nothing = Nothing still lacking is farmed with resin.
planner-resin-no-source = No source is counted: choose them in the options.
planner-resin-about = About { $days } at { $per_day } resin a day, world level { $level }
planner-resin-per-day-error = Resin a day is a whole number from 1 to { $most }.
planner-world-level = World level
planner-world-level-help = Bosses give more materials as it rises; ley lines give their most from 6.
planner-resin-per-day = Resin a day
planner-resin-per-day-help = 180 regenerate in a day; add what you refill or take from Fragile Resin.
planner-resin-sources = Count
planner-resin-sources-help = Domains count at their highest level. Weekly bosses, gems, ores, enemy drops and local specialties take no resin counted here.
planner-resin-title = Resin estimate
planner-resin-not-saved = The resin options were not saved

## The Battle Pass

planner-pass-open = Battle Pass…
planner-pass = Battle Pass
planner-pass-close = Close
planner-pass-level = Level reached
planner-pass-period = This period ends on { $end }, in { $days ->
        [one] { $days } day
       *[other] { $days } days
    }; the level then starts again at 0.
planner-pass-track = Pass
planner-pass-free = Free
planner-pass-premium = Gnostic Hymn
planner-pass-plan = Reward plan
planner-pass-plan-no-artifact-exp = Mora, Character EXP, Weapon EXP
planner-pass-plan-no-weapon-exp = Mora, Character EXP, Artifact EXP
planner-pass-plan-no-character-exp = Mora, Weapon EXP, Artifact EXP
planner-pass-plan-no-mora = Character EXP, Weapon EXP, Artifact EXP
planner-pass-plan-help = The three reward types picked in the game: the levels’ rewards follow them.
planner-pass-counted = Count in “Still needed”
planner-pass-counted-help = The rewards of the levels still to come count as if they were in your bag.
planner-pass-to-come = Still to come, levels { $from } to { $to }
planner-pass-to-come-none = Every level is reached: nothing is left to come.
planner-pass-boxes-title = Boxes to pick from
planner-pass-boxes-help = Each box gives the series you pick when you open it. Left to the planner, they go to what your plan lacks, in its order.
planner-pass-box-guides = Guides
planner-pass-box-philosophies = Philosophies
planner-pass-box-specialties = Local specialties
planner-pass-box-count = { $count ->
        [one] { $count } box
       *[other] { $count } boxes
    } of { $size }
planner-pass-pick-auto = What your plan lacks
planner-pass-left = { $count ->
        [one] { $count } box
       *[other] { $count } boxes
    } your plan doesn’t need: yours to pick.
planner-pass-reset = Reset to 0
planner-pass-reset-help = Sets the level back to 0, as a new period does.
planner-pass-done = Done

## Pausing an entry, the compact view, "Still needed"'s switches

planner-pause-tooltip = Pause { $name }: kept in the plan, left out of what it costs
planner-resume-tooltip = Resume { $name }
planner-paused-note = Paused: left out of "Still needed" and the resin.
planner-entries-paused = { $count ->
        [one] { $count } entry
       *[other] { $count } entries
    } · { $paused } paused
planner-compact = Compact view
planner-missing-only = Missing only
planner-crafting = Craft from lower tiers
planner-crafting-not-saved = Crafting from lower tiers wasn't saved
planner-all-covered = Your inventory covers everything.
# "Still needed"'s group of the materials a custom entry names, not in the game data.
planner-named-materials = Typed by hand
planner-talents-to = All talents to
