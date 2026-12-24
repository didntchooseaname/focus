# Ce qui arrive à Focus de l’extérieur de sa fenêtre : adresses, fichiers, lignes d’un terminal.

arriving-bad-name = Adresse non suivie : { $path } est caché, ou contient des caractères invisibles
arriving-too-long = Adresse non suivie : ce qu'elle transporte est trop long
arriving-nothing-copied = Rien d'écrit : l'adresse demande le texte copié, et aucun texte n'est copié
arriving-new = Nouvelle note
arriving-changes = Cette note existe déjà et change
arriving-loose = { $path } n'est dans aucun coffre connu de Focus. Ouvrez son dossier comme coffre pour le lire.
arriving-missing =
    { $count ->
        [one] Introuvable : { $path }
       *[other] { $count } fichiers sont introuvables, dont { $path }
    }
arriving-one-vault = Une fenêtre montre un seul coffre. Non ouverts : { $names }

arriving-capture-empty = il n'y a aucun texte à ajouter
arriving-capture-too-long = le texte dépasse { $size }
arriving-capture-not-text = ce qui a été lu n'est pas du texte en UTF-8
arriving-capture-unread = le texte n'a pas pu être lu : { $detail }
arriving-capture-no-vault = aucun coffre n'a encore été ouvert, ou le dernier a disparu. Ouvrez-en d'abord un dans Focus
arriving-capture-settings = les réglages sont illisibles, et ce sont eux qui disent quelle note reçoit la ligne : { $detail }
arriving-capture-unanswered = la fenêtre n'a pas dit si elle l'a écrite. Regardez dans la note avant de l'ajouter de nouveau
