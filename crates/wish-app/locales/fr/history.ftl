# Le compteur de vœux : l’historique d’un type de bannière, en tableau et par
# bannière, ses graphiques, et le comptage des vœux à la main.

history-title = Historique
history-mode-wishes = Vœux
history-mode-stats = Statistiques
history-mode-banners = Bannières
history-show-rarity = Afficher les vœux { $stars }★
history-hide-rarity = Masquer les vœux { $stars }★
history-table-label = Vœux { $title }
history-unknown-item = Inconnu

## Le tableau

history-col-item = Objet
history-col-type = Type
history-col-pity = Pity
history-col-rate-up = Vedette
history-col-banner = Bannière
history-col-time = Date
history-character = Personnage
history-weapon = Arme
history-no-match = Aucun vœu ne correspond aux raretés choisies
history-rows-per-page = Lignes par page
history-shown = { $first }–{ $last } sur { $total }
history-none = Aucun vœu
history-wish-count = { $count ->
        [one] { $count } vœu
       *[other] { $count } vœux
    }
# Sous le titre, le type de bannière d’un coup d’œil.
history-five-pity-label = Pity 5★
history-four-pity-label = Pity 4★
history-pity-of = { $pity } / { $hard }
history-next-five-label = Prochain 5★
history-guaranteed = Garanti

## Graphiques

history-by-rarity = Par rareté
# Sous le total du donut.
history-wishes-word = { $count ->
        [one] vœu
       *[other] vœux
    }
history-wishes = Vœux
history-per-banner = Vœux par bannière
history-banner-tooltip = { $total } · { $five } × 5★ · { $four } × 4★

## Bannières

history-five-history = Historique des 5★
history-pity-out-of = pity sur { $cap }
history-no-five-on-banner = Aucun 5★ sur cette bannière.
history-in-figures = En chiffres
history-primogem-count = { $count } primo-gemmes
history-total = Total
history-share = Part
history-average = Pity moy.
# Une ligne du tableau 5★/4★, sous sa rareté : les 50/50 (ou 75/25) gagnés.
# Court, la colonne est étroite ; l’étiquette au-dessus dit 50/50 ou 75/25.
history-won-odds = Gagnés{ $odds ->
       *[other] {""}
    }
# L’historique des 5★ : quels résultats, dans quel ordre, d’un coup d’œil.
history-five-all = Tous
history-five-won = Gagnés
history-five-lost = Perdus
history-five-guaranteed = Garantis
history-five-order = Ordre des 5★
history-sort-newest = Plus récents
history-sort-oldest = Plus anciens
history-sort-lowest-pity = Pity la plus basse
history-sort-highest-pity = Pity la plus haute
history-sort-name = Nom
history-lowest-pity = Pity la plus basse
history-highest-pity = Pity la plus haute
history-win-streak = { $odds } gagnés d’affilée
history-win-record = Record de { $odds } gagnés d’affilée
history-five-none-match = Aucun 5★ ne correspond.
# Les cartes des bannières.
history-banners-title = { $count ->
        [one] { $count } bannière
       *[other] { $count } bannières
    }
history-banner-version = Version des bannières
history-banner-order = Ordre des bannières
history-all-versions = Toutes les versions
history-version = Version { $major }.x
history-banner-sort-newest = Plus récentes
history-banner-sort-wishes = Plus de vœux
history-banner-sort-pity = Meilleure pity 5★
history-open-now = En cours
history-five-count = { $count } × 5★
history-banner-secondary = { $primogems } primo-gemmes · { $four } × 4★
history-more-fives = + { $count ->
        [one] { $count } autre
       *[other] { $count } autres
    }
history-banner-fives = { $count } × 5★ sur cette bannière, dans l’ordre des vœux.

## Comptage à la main

history-save-failed = Impossible d’enregistrer le vœu
history-add-title = Ajouter un 4★ ou un 5★ à { $pool }
history-add = Ajouter
history-delete-title = Supprimer { $what } du { $time } ?
history-delete-the-wish = le vœu { $stars }★
history-delete-help = Il a été saisi à la main. Une sauvegarde est faite d’abord.
history-delete-button = Supprimer le vœu
history-delete-failed = Impossible de supprimer le vœu
history-deleted = Vœu supprimé.
history-pity-placeholder = Comptée d’après les vœux précédents
history-choose-item-error = Choisissez l’objet obtenu.
history-pity-error = La pity est un nombre entier de 1 à { $most }. Laissez-la vide pour qu’elle soit comptée.
history-item = Objet
history-choose-item = Choisir un objet
history-pity = Pity
history-pity-help = Laissez vide pour la compter d’après les vœux d’avant.
history-item-character = { $name } · personnage { $stars }★
history-item-weapon = { $name } · arme { $stars }★
history-item-other = { $name } · objet { $stars }★
history-add-three = Ajouter { $count ->
        [one] { $count } vœu 3★ fait
       *[other] { $count } vœux 3★ faits
    } maintenant
history-add-item = Ajouter un 4★ ou un 5★…
history-delete = Supprimer…
history-delete-tooltip = Supprimer le vœu choisi, saisi à la main
