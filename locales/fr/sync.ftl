sync-error-git-missing = Git est introuvable. Installez git, ou indiquez son chemin dans FOCUS_GIT.
sync-error-inside = Le coffre est dans le dépôt git { $path }. La synchronisation demande un coffre qui est son propre dépôt, ou un dossier hors de tout dépôt.
sync-error-unfinished = Une opération git ({ $kind }) est restée inachevée dans le coffre. Terminez-la ou annulez-la avec git, puis synchronisez à nouveau.
sync-error-busy = Une autre commande git travaille dans le coffre. La synchronisation réessaie bientôt.
sync-error-detached = Le coffre n'est sur aucune branche. Passez sur { $branch } avec git, puis synchronisez à nouveau.
sync-error-branch = Le coffre est sur la branche { $current } et la synchronisation utilise { $wanted }. Changez la branche dans les Réglages, ou passez sur { $wanted }.
sync-error-auth = Le serveur a refusé les identifiants. Vérifiez le jeton dans Réglages, Synchronisation.
sync-error-not-a-token = Ce qui est gardé comme jeton d'accès n'en est pas un : un jeton n'a ni espace ni lettre spéciale. Rien n'a été envoyé. Vérifiez le jeton dans Réglages, Synchronisation.
sync-error-not-found = Le dépôt { $repository } est introuvable, ou le jeton ne le voit pas.
sync-error-network = Le serveur n'a pas pu être joint : { $detail }
sync-error-remote-ahead = Le serveur a des changements que cet appareil n'a pas, et le sens est Envoyer seulement.
sync-error-push = Le serveur a refusé les changements : { $detail }
sync-error-changed = Une note a changé pendant que la synchronisation rapportait la version du serveur. Rien n'est perdu ; la synchronisation réessaie bientôt.
sync-error-stopped = La synchronisation a été arrêtée.
sync-error-git = Git a échoué à l'étape { $step } : { $detail }
sync-error-io = { $path } : { $detail }
sync-error-incomplete = La synchronisation n'est pas réglée. Remplissez le service, le serveur et le dépôt dans Réglages, Synchronisation.
sync-notice-conflicts = { $count ->
        [one] Une note a changé ici et sur un autre appareil. Votre texte reste dans la note ; l'autre version est dans une copie à côté.
       *[other] { $count } notes ont changé ici et sur un autre appareil. Votre texte reste dans chaque note ; les autres versions sont dans des copies à côté.
    }
sync-notice-review = Examiner
sync-notice-too-large = { $count ->
        [one] 1 fichier dépasse { $limit } et reste sur cet appareil.
       *[other] { $count } fichiers dépassent { $limit } et restent sur cet appareil.
    }
sync-notice-started = Le coffre est maintenant un dépôt git, synchronisé avec le serveur.
sync-notice-failed = La synchronisation a échoué. { $detail }
sync-status-running = Synchronisation
sync-status-conflicts = { $count ->
        [one] 1 conflit
       *[other] { $count } conflits
    }
sync-status-conflicts-tip = Le texte de cet appareil est resté dans la note, et l'autre est dans une copie à côté. Comparez-les, gardez ce que vous voulez, puis supprimez la copie.
sync-status-failed = Synchronisation échouée
sync-status-failed-tip = { $time }. { $detail }
sync-status-done = Synchronisé
sync-status-done-tip = Dernière synchronisation { $time }. Fichiers envoyés : { $sent }. Reçus : { $received }.
sync-status-idle = Synchroniser
sync-status-idle-tip = Pas encore synchronisé sur cet appareil.
sync-answer-send = Les supprimer aussi sur le serveur
sync-answer-restore = Les remettre
sync-answer-apply = Les supprimer aussi ici
sync-answer-keep = Les garder
sync-question-more = { $count } de plus
sync-question-here = { $count ->
        [one] 1 fichier a été supprimé sur cet appareil ({ $names }). La synchronisation retient la suppression jusqu'à votre choix.
       *[other] { $count } fichiers ont été supprimés sur cet appareil ({ $names }). La synchronisation retient les suppressions jusqu'à votre choix.
    }
sync-question-server = { $count ->
        [one] { $device } a supprimé 1 fichier sur le serveur ({ $names }). Il reste sur cet appareil jusqu'à votre choix.
       *[other] { $device } a supprimé { $count } fichiers sur le serveur ({ $names }). Ils restent sur cet appareil jusqu'à votre choix.
    }
sync-question-server-unknown = { $count ->
        [one] Un autre appareil a supprimé 1 fichier sur le serveur ({ $names }). Il reste sur cet appareil jusqu'à votre choix.
       *[other] Un autre appareil a supprimé { $count } fichiers sur le serveur ({ $names }). Ils restent sur cet appareil jusqu'à votre choix.
    }
sync-notice-kept = { $count ->
        [one] 1 fichier supprimé sur un autre appareil a été gardé ici et renvoyé au serveur.
       *[other] { $count } fichiers supprimés sur un autre appareil ont été gardés ici et renvoyés au serveur.
    }
sync-notice-recovered = Une synchronisation interrompue plus tôt a été terminée. Rien n'a été perdu.
sync-notice-restored = { $count ->
        [one] 1 fichier supprimé est revenu.
       *[other] { $count } fichiers supprimés sont revenus.
    }
sync-notice-restore-failed = Les fichiers n'ont pas pu être remis : { $detail }
sync-status-question = Suppressions à confirmer
