# Les tableaux de notes, sur les vues d'un fichier `.base`.

bases-view = Vue affichée
bases-new = Nouveau tableau de notes
bases-first-view = Tableau
bases-made = Tableau { $name } créé.
bases-filter = Filtrer les lignes
bases-columns = Colonnes
bases-count =
    { $rows ->
        [one] { $rows } ligne
       *[other] { $rows } lignes
    }
bases-making = Préparation du tableau…
bases-empty = Aucune note dans cette vue : ses filtres les écartent toutes.
bases-none = Aucune ligne ne contient ces mots.
bases-sort-up = Trier par ordre croissant
bases-sort-down = Trier par ordre décroissant
bases-sort-none = Ne pas trier par cette colonne
bases-group = Grouper par cette colonne
bases-earlier = Déplacer vers le début
bases-later = Déplacer vers la fin
bases-hide = Masquer cette colonne
bases-fit = Ajuster la largeur au contenu
bases-summary = Résumé
bases-summary-none = Aucun résumé
bases-ascending = croissant
bases-descending = décroissant
bases-edit = Modifier
bases-clear = Vider la cellule
bases-cell-empty = vide
bases-cell = { $column } : { $value }
bases-unkept = Changé ici seulement : le fichier est écrit d'une façon que Focus ne modifie pas.
bases-odd = La note écrit cette propriété sur plusieurs lignes. Changez-la dans la note.
bases-fixed = Cette cellule vient d'une formule ou du fichier lui-même. Elle ne s'écrit pas ici.
bases-not-number = Écrivez un nombre, comme 12 ou 3.5.
bases-not-date = Écrivez une date, comme 2025-06-20.
bases-not-datetime = Écrivez une date et une heure, comme 2025-06-20T10:30.
bases-no-day = Ce jour n'existe pas.
bases-no-time = Cette heure n'existe pas.
bases-error-row = { $expression } n'a pas de valeur pour { $path } : { $detail }
bases-error-cycle = Ces formules ont besoin les unes des autres : { $names }
bases-error-chain = Trop de formules dépendent les unes des autres à la suite.
bases-error-summary = Cette base n'a pas de résumé nommé { $name }, que demande { $column }.
bases-code = Afficher le code
bases-open-file = Ouvrir { $path }
bases-missing = Il n'y a pas de base { $path } dans le coffre.
bases-not-rewritten = La note n'a pas été modifiée : son bloc dit autre chose maintenant, ou la note est en lecture seule.
bases-view-kind = Focus montre cette vue comme un tableau : il ne connaît pas le type { $type }.
