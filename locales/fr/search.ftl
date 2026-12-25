search-placeholder = Rechercher dans le coffre
search-searching = Recherche en cours…
search-no-results = Aucun résultat
search-results-count =
    { $count ->
        [one] { $count } résultat dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] { $count } résultats dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-results-truncated = Résultats coupés à { $limit } notes. Affinez la requête.
search-option-case = Respecter la casse
search-option-word = Mot entier
search-option-regex = Expression régulière
search-sort-relevance = Pertinence
search-sort-path = Chemin
search-sort-newest = Plus récentes d'abord
search-sort-oldest = Plus anciennes d'abord
search-tags-empty = Aucun tag dans ce coffre.
search-empty-title = Rechercher dans vos notes
search-empty-hint = Saisissez des mots, ou une phrase entre guillemets. Des opérateurs comme tag: et path: précisent la recherche.
search-none-hint = Essayez moins de mots, ou désactivez la casse et le mot entier.
search-clear = Effacer la recherche
search-hint-open = Ouvrir
search-meant = Vouliez-vous dire « { $words } » ?
search-ask = Interroger l'assistant sur « { $words } »
search-diag-unclosed-quote = Guillemet non fermé
search-diag-invalid-regex = Expression régulière invalide : { $detail }
search-diag-unknown-operator = Opérateur inconnu { $name } : cherché comme texte
search-diag-missing-value = { $operator } attend une valeur
search-diag-unclosed-parenthesis = Parenthèse non fermée
search-replace-toggle = Remplacer dans tout le coffre
search-replace-placeholder = Remplacer par
search-replace-reading = Lecture des notes…
search-replace-summary =
    { $lines ->
        [one] { $lines } ligne à modifier dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] { $lines } lignes à modifier dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-replace-no-terms = La requête ne contient aucun texte à remplacer.
search-replace-done =
    { $count ->
        [one] { $count } occurrence remplacée dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] { $count } occurrences remplacées dans { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-meaning-empty-title = Recherche par le sens
search-meaning-ai-off-hint = Les fonctions d'IA sont désactivées dans Réglages › IA. La recherche par le sens en a besoin, avec son propre interrupteur dans Réglages › Recherche.
search-meaning-not-local-hint = L'adresse { $address } n'est pas sur cette machine. Saisissez une adresse locale comme http://127.0.0.1:11434/v1, ou choisissez un service en ligne, dans Réglages › Recherche.
search-meaning-goes-to = Ce que vous cherchez est aussi envoyé à { $service }
search-meaning-ask = Voir la question
search-meaning-trust = Voir ce qui a été trouvé
search-meaning-not-sealed = L'adresse { $address } ne commence pas par https : rien n'y est envoyé.
search-meaning-unfinished = L'autre service demande une adresse et le nom d'un modèle. Saisissez les deux dans Réglages › Recherche.
search-meaning-untrusted = { $service } ne reçoit rien de ce coffre tant que vous ne lui faites pas confiance.
search-meaning-unasked = Rien ne part vers { $service } avant votre accord pour ce coffre.
search-meaning-declined = Vous avez refusé { $service } : rien de ce coffre n'y part.
search-meaning-waiting = { $service } demande d'attendre { $wait } : { $done } notes indexées sur { $total }
search-meaning-spent = Les mots du jour pour { $service } sont épuisés. { $done } notes sur { $total } sont indexées, la suite reprend demain.
search-meaning-question-spent = Les mots du jour pour { $service } sont épuisés : cette recherche n'a pas été envoyée.
search-meaning-offline = { $service } ne répond pas. Vérifiez le réseau.
search-meaning-no-key = Il n'y a pas de clé pour { $service }. Saisissez-la dans Réglages › Recherche.
search-meaning-key-refused = { $service } a refusé la clé.
search-meaning-no-credit = Le compte chez { $service } n'a plus de crédit.
search-meaning-busy = { $service } reçoit trop de requêtes en ce moment.
search-meaning-unknown-model = { $service } n'a pas le modèle { $model }.
search-meaning-secrets-unread = Les secrets des engagements sont illisibles : rien n'est envoyé.
search-meaning-words-go-on = La recherche par mots continue.
search-meaning-open-settings = Ouvrir les réglages
search-meaning-loading = Lecture de l'index du sens…
search-meaning-indexing = Indexation pour la recherche par le sens : { $done } notes sur { $total }
search-meaning-unreachable = Le serveur d'embeddings à l'adresse { $address } ne répond pas. Lancez Ollama, LM Studio ou llama.cpp avec le modèle { $model }, ou changez l'adresse dans Réglages › Recherche.
search-meaning-refused = Le serveur d'embeddings a refusé la requête : { $detail }
search-meaning-unreadable = La réponse du serveur d'embeddings est illisible : { $detail }
search-meaning-retry = Réessayer
search-meaning-similarity = Similarité entre la requête et le passage le plus proche, de 0 à 1
search-consent-title = Envoyer le texte de vos notes à { $service } ?
search-consent-detail = Le service à l'adresse { $address } recevrait le texte de ce coffre. Notes : { $notes }. Mots : environ { $words }. Il reçoit ensuite chaque passage qui change, et ce que vous cherchez. Focus masque les secrets qu'il reconnaît. Les engagements, les notes cachées et les dossiers exclus restent ici. Le service peut vous facturer.
search-consent-yes = Envoyer le texte
search-consent-no = Ne rien envoyer
