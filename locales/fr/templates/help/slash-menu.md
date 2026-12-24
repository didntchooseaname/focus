# Le menu « / »

Tapez `/` en début de ligne ou après une espace : une liste s'ouvre sous le curseur. Le `+` à côté d'un bloc, ou Ctrl Maj Entrée, l'ouvre sur une nouvelle ligne dessous. Retour à [[index|l'aide]].

## S'en servir

Continuez à taper pour filtrer. Les mots de votre langue et ceux de l'anglais marchent : `/table` trouve le tableau partout. Entrée insère, Échap ferme, et effacer le `/` abandonne. Ce que vous avez utilisé en dernier vient d'abord.

## Ce qu'il insère

| Groupe | Entrées |
|---|---|
| Mise en forme | titres, gras, italique, barré, surligné, code, citation, filet |
| Listes | puces, numéros, tâches |
| Blocs | code, tableau, encadrés, bloc repliable, formule, note de bas de page, commentaire |
| Liens et médias | note, adresse, note incluse, image, tag, fichier |
| Diagrammes | organigramme, séquence, états, classes, entités, Gantt, secteurs, carte mentale, frise |
| Insertions | date, heure, modèle, propriété, table des matières |
| IA | les actions de l'assistant |
| Ops | entrée de journal, constat, hôte, identifiant, variable, commande, preuve |

Une entrée qui ne peut pas encore servir est montrée, et dit pourquoi.

## Diagrammes

Un bloc de code dont la langue est `mermaid` s'affiche en dessin. Cliquez dessus pour changer son code : le dessin suit dessous.

```mermaid
flowchart LR
  A[Début] --> B{Question}
  B -->|oui| C[Faire]
  B -->|non| D[Arrêter]
```

Une boîte peut mener à une note : voir [[links-and-embeds|Liens et inclusions]].
