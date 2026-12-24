# Liens et inclusions

Un lien compte où qu'il soit écrit, et il reste juste quand une note est renommée ou déplacée. Retour à [[index|l'aide]].

## Les écrire

| Vous écrivez | Sens |
|---|---|
| `[[Note]]` | lien vers une note, par son nom |
| `[[Note\|mots]]` | le même, affiché `mots` |
| `[[Note#Titre]]` | lien vers un titre |
| `[[Note#^bloc]]` | lien vers le bloc qui finit par `^bloc` |
| `[mots](dossier/note.md)` | lien Markdown, depuis le dossier de la note |
| `![[Note]]` | la note, incluse sur place |
| `![[image.png\|300]]` | image, large de 300 points |
| `#tag/partie` | tag |
| `[^1]` | note de bas de page, écrite `[^1]: mots` sur sa propre ligne |

Un clic suit le lien, Ctrl clic l'ouvre dans un nouvel onglet. Le lien d'une note qui n'existe pas propose de la créer.

## Où mène un nom

Focus lit les noms comme Obsidian : un chemin depuis la note, un chemin depuis la racine du coffre, le fichier qui porte ce nom, puis un alias donné dans les propriétés d'une note.

## Partout dans une note

Les liens comptent dans le texte, dans les tableaux et les encadrés, dans les propriétés, dans un canevas, et dans les boîtes d'un diagramme (`A["Voir [[Note]]"]`). Tous suivent un renommage. Les réglages, section Fichiers et liens, permettent de l'éviter.

## Autour d'une note

La page Liens, à droite, donne les notes qui mènent ici, celles qui nomment cette note sans lien, où vont ses propres liens, et ceux qui ne mènent nulle part, avec ce qu'ils visaient peut-être. Une mention devient un lien d'une pression, et toutes à la fois aussi. Tout s'annule.

> [!note] Encadrés
> Une citation qui commence par `[!note]`, `[!warning]` ou une autre sorte d'Obsidian s'affiche comme cet encadré. `[!note]-` commence fermé et `[!note]+` ouvert.
