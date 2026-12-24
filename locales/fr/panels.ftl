# Les panneaux du coffre à côté des fichiers : tags, signets, tâches et calendrier.
vault-tags-filter = Filtrer les tags
vault-tags-none = Aucun tag n'a ces lettres.
vault-tags-by-use = Les plus utilisés d'abord
vault-tags-search = Voir les notes
vault-tags-rename-hint =
    { $notes ->
        [one] Entrée le renomme dans { $notes } note, avec les tags qu'il contient. Échap le laisse.
       *[other] Entrée le renomme dans { $notes } notes, avec les tags qu'il contient. Échap le laisse.
    }
vault-tags-not-renamed = Le tag n'a pas été renommé : { $detail }

vault-bookmark-removed = { $name } n'est plus dans les signets
vault-bookmark-added = { $name } est dans les signets
vault-bookmark-gone = { $name } n'est plus dans le coffre. Son signet reste, au cas où il reviendrait.
vault-recent-remove = Retirer de cette liste
vault-recent-removed = { $name } n'est plus dans les notes récentes
vault-recent-clear = Effacer les notes récentes
vault-recent-cleared = Notes récentes effacées
vault-menu-up = Monter
vault-menu-down = Descendre

vault-tasks-to-do = À faire
vault-tasks-filter = Filtrer les tâches
vault-tasks-none = Aucune tâche ne contient ces mots.
vault-tasks-all-done = Il ne reste rien à faire.
vault-tasks-none-done = Aucune tâche n'est encore faite.
vault-tasks-not-changed = La tâche n'a pas été modifiée : { $detail }

vault-cut-links-question = Des liens vers « { $to } » étaient en cours d'écriture, et le changement a été coupé
vault-cut-undo-question = Des notes retrouvaient leur ancien texte, et le changement a été coupé
vault-cut-texts-detail =
    { $count ->
        [one] { $count } note reste à modifier.
       *[other] { $count } notes restent à modifier.
    }

panels-links-from-none = Aucune note ne mène encore ici. Écrivez [[{ $title }]] dans une autre note pour créer un lien vers celle-ci.
panels-links-to-none = Cette note ne mène encore à rien. Tapez [[ dans son texte pour choisir une note.
panels-links-link-all =
    { $count ->
        [one] Lier la mention
       *[other] Lier les { $count } mentions
    }
panels-links-link-note = Faire des liens des mentions de cette note
panels-links-part-gone = « { $part } » n'est plus dans cette note
panels-links-linked =
    { $count ->
        [one] { $count } mention est devenue un lien
       *[other] { $count } mentions sont devenues des liens
    }
panels-links-pointed =
    { $count ->
        [one] { $count } lien mène maintenant à { $name }
       *[other] { $count } liens mènent maintenant à { $name }
    }
panels-links-left =
    { $count ->
        [one] { $count } note est restée telle quelle. { $detail }
       *[other] { $count } notes sont restées telles quelles. La première : { $detail }
    }
panels-links-not-written = Les liens n'ont pas été écrits : { $detail }
panels-links-point = Mener à { $name }
panels-links-copy-address = Copier l'adresse
panels-links-copy-name = Copier le nom

panels-info-reading = Temps de lecture
panels-info-reading-minutes = { $minutes } min
panels-info-tasks = Tâches faites
panels-info-tasks-done = { $done } sur { $total }
panels-info-versions = Versions
panels-info-versions-off = Non gardées
panels-info-copies = Copies en conflit
panels-info-empty = Vide

panels-broken-filter = Filtrer les liens cassés
panels-broken-none = Aucun lien cassé ni aucune note n'a ces lettres.

panels-near-title = Proches par le sens
panels-near-below =
    { $count ->
        [one] { $count } note proche par le sens
       *[other] { $count } notes proches par le sens
    }
panels-model-asked = Demande du modèle au serveur…
panels-model-fetching = Téléchargement : { $done } sur { $total }
panels-model-fetch = Télécharger avec Ollama
panels-model-missing = Le serveur d'embeddings n'a pas le modèle { $model }. Avec Ollama, vous pouvez aussi taper : ollama pull { $model }
panels-model-not-fetched = Le modèle { $model } n'a pas été téléchargé : { $detail }

panels-replace-start = Tapez ce qu'il faut chercher en haut, et ce qui le remplace en dessous.
panels-replace-groups = Remplacer par… ($1, $2)
panels-replace-in-a-row = Ici, les mots doivent se suivre. Écrivez OR entre eux pour remplacer chacun.
panels-replace-take = Remplacer ici
panels-replace-leads = Un lien de cette ligne mènera ailleurs
panels-replace-leave-all = Tout écarter
panels-replace-take-all = Tout reprendre
panels-replace-apply = Remplacer { $count }
panels-replace-delete = Supprimer { $count }
panels-replace-writing = Écriture…
panels-replace-left-out =
    { $count ->
        [one] { $count } ligne est écartée
       *[other] { $count } lignes sont écartées
    }
panels-replace-links =
    { $count ->
        [one] { $count } ligne change où mène un lien
       *[other] { $count } lignes changent où mène un lien
    }
panels-replace-kept =
    { $count ->
        [one] { $count } occurrence reste : nom, nombre ou date
       *[other] { $count } occurrences restent : noms, nombres et dates
    }
panels-replace-more = Ce sont les premières lignes. Remplacez-les pour voir la suite.
panels-replace-not-done = Rien n'a été remplacé : { $detail }
panels-replace-cut-question = « { $words } » était en cours de remplacement par « { $with } », et le changement a été interrompu

panels-given-attached =
    { $count ->
        [one] { $count } fichier est avec les pièces jointes.
       *[other] { $count } fichiers sont avec les pièces jointes.
    }
panels-given-there =
    { $count ->
        [one] { $name } y est déjà.
       *[other] { $count } y sont déjà.
    }
panels-given-refused = { $name } n'a pas été copié : { $detail }.
panels-given-others =
    { $count ->
        [one] { $count } autre n'a pas été copié non plus.
       *[other] { $count } autres n'ont pas été copiés non plus.
    }
panels-given-stopped =
    { $count ->
        [one] Arrêté : { $count } n'a pas été copié.
       *[other] Arrêté : { $count } n'ont pas été copiés.
    }
panels-given-back =
    { $count ->
        [one] { $name } est dans la corbeille du coffre.
       *[other] { $count } fichiers et dossiers sont dans la corbeille du coffre.
    }
panels-given-stays =
    { $count ->
        [one] { $name } a changé depuis, et reste.
       *[other] { $count } ont changé depuis, et restent.
    }
panels-given-nothing = Rien n'a été copié : { $detail }
panels-given-picture = L'image
panels-given-copying = Copie : { $count } ({ $size })
panels-search-more = { $count }+ dans { $files }+ notes
panels-search-unread = Des notes n'ont pas été lues. Précisez la recherche.
