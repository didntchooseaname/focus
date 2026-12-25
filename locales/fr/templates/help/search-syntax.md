# Recherche

Ctrl Maj F cherche dans toutes les notes pendant que vous tapez. Retour à [[index|l'aide]].

## Mots

Tous les mots doivent être dans la note. Les majuscules et les accents ne comptent que si vous en tapez.

| Vous tapez | Trouve |
|---|---|
| `golden ticket` | les notes avec les deux mots |
| `"golden ticket"` | les notes avec ces mots à la suite |
| `golden OR silver` | les notes avec l'un ou l'autre |
| `golden -silver` | les notes avec le premier et sans le second |
| `(golden OR silver) -lab` | les parenthèses groupent |
| `/CVE-\d{4}-\d+/` | une expression régulière |

## Opérateurs

| Opérateur | Cherche dans | Exemple |
|---|---|---|
| `tag:` | les tags, avec ceux qu'ils contiennent | `tag:red-team` |
| `path:`, `file:` | le chemin, le nom du fichier | `path:Projets` |
| `title:`, `heading:` | le titre, les titres de la note | `heading:Résumé` |
| `task:`, `task-todo:`, `task-done:` | les tâches, à faire, faites | `task-todo:rapport` |
| `prop:` | les propriétés | `prop:statut=prêt` |
| `content:` | le texte seulement | `content:budget` |
| `line:`, `block:`, `section:` | des mots dans la même ligne, le même bloc, la même section | `line:(golden ticket)` |

Un opérateur vaut pour le mot qui le suit, ou pour tout ce que contiennent les parenthèses qui le suivent. Un opérateur qui n'existe pas est cherché comme du texte, et le panneau le dit. Un bloc est un paragraphe, une liste, un tableau ou un morceau de code ; une section va d'un titre au suivant.

Quand aucune note ne correspond, le panneau propose le mot le plus proche parmi ceux de vos notes.

## Recherche par le sens

Sous les notes qui ont les mots viennent celles dont le sens est proche, quels que soient leurs mots. Il faut un modèle. Avec un modèle de votre propre machine, par exemple avec Ollama, aucune note n'en sort. Un service en ligne convient aussi : il reçoit le texte de vos notes, secrets masqués, et ce que vous cherchez. Focus vous le demande d'abord, pour chaque coffre, et dit combien partirait. Les réglages, section Recherche, ont ce choix, la limite de mots par jour, et les boutons qui l'arrêtent et jettent l'index.

Avec l'IA active, une ligne sous les résultats interroge l'assistant sur les mots de la requête. Choisissez-la, ou appuyez sur Ctrl Maj Entrée dans le champ. Entrée seule n'envoie rien.

## Remplacer dans le coffre

Ctrl Maj R ajoute un second champ. Chaque ligne qui changerait est montrée comme elle est et comme elle sera, et vous pouvez écarter une ligne ou une note entière. Rien n'est écrit avant votre accord, et une pression annule le tout. Avec une expression régulière, `$1` est son premier groupe.
