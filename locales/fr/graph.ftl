graph-title = Graphe
graph-empty = Aucune note à dessiner pour l'instant.
graph-stats =
    { $notes ->
        [one] { $notes } note
       *[other] { $notes } notes
    }, { $links ->
        [one] { $links } lien
       *[other] { $links } liens
    }
graph-filter-orphans = Orphelins
graph-show-tags = Afficher les nœuds de tags
graph-show-unresolved = Afficher les liens non résolus
graph-show-attachments = Afficher les pièces jointes
graph-find-node = Rechercher un nœud
graph-force-repulsion = Répulsion
graph-force-distance = Distance des liens
graph-force-gravity = Gravité
graph-settling = Calcul de la disposition…
graph-node-degree =
    { $incoming ->
        [one] { $incoming } lien entrant
       *[other] { $incoming } liens entrants
    }, { $outgoing ->
        [one] { $outgoing } lien sortant
       *[other] { $outgoing } liens sortants
    }
graph-controls = Réglages du graphe
graph-zoom-in = Zoomer
graph-zoom-out = Dézoomer
graph-zoom-fit = Tout afficher
graph-find-none = Aucun nœud ne correspond
graph-animate = Animer
graph-animate-preparing = Préparation de la relecture…
graph-animate-play = Lire
graph-animate-pause = Pause
graph-animate-end = Graphe complet
graph-animate-speed = Vitesse de la relecture : { $speed }
graph-animate-speed-half = 0,5x
graph-animate-speed-one = 1x
graph-animate-speed-two = 2x
graph-animate-speed-four = 4x
graph-alone = Aucune note ne pointe vers celle-ci, et elle ne pointe encore vers rien.
graph-no-note = Ouvrez une note pour voir ce qui l'entoure.
graph-all-hidden = Les filtres masquent toutes les notes.
graph-show-all = Tout afficher
graph-open-whole = Ouvrir le graphe entier
graph-steps = Liens autour de la note
graph-colors-root = À la racine
graph-colors-others = Autres
graph-group-hide = Masquer { $name }
graph-group-show = Afficher { $name }
graph-find-place = { $at } sur { $count }
graph-find-next = Résultat suivant
graph-find-only = N'afficher que les résultats
graph-node-links =
    { $count ->
        [one] { $count } lien
       *[other] { $count } liens
    }
graph-node-tag =
    { $count ->
        [one] Sur { $count } note
       *[other] Sur { $count } notes
    }
graph-node-missing =
    { $count ->
        [one] Cette note n'existe pas encore, { $count } note pointe vers elle
       *[other] Cette note n'existe pas encore, { $count } notes pointent vers elle
    }
graph-animate-time = Date dans la relecture
graph-node-reveal = Montrer dans les fichiers
graph-node-create = Créer cette note
