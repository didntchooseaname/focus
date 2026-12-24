# Premiers pas

Un coffre, une fenêtre, et une seule page où l'on lit et où l'on écrit. Retour à [[index|l'aide]].

## Ouvrir un coffre

Un coffre est un dossier de fichiers Markdown. Ctrl Maj O mène à un autre coffre, et les derniers y sont listés. Le lancement suivant rouvre le dernier coffre avec ses onglets, chacun là où vous l'aviez laissé.

Focus n'écrit dans le coffre que ce que vous demandez. Ses caches sont dans `~/.cache/focus`, les versions de vos notes et les conversations dans `~/.local/share/focus`, vos réglages dans `~/.config/focus`.

Le coffre de quelqu'un d'autre peut contenir des liens qui en sortent, ou des extensions. Focus demande alors si vous lui faites confiance. D'ici là, l'assistant et les agents peuvent le lire et n'y changent rien.

## La fenêtre

- À gauche : les fichiers, la recherche, les tags, les signets et le calendrier des notes du jour. Ctrl Maj B les affiche ou les masque.
- À droite : le plan de la note, ses liens, ce qu'on sait d'elle, le graphe autour d'elle et l'assistant. Ctrl Alt B.
- En bas : les tâches du coffre et les liens qui ne mènent nulle part. Ctrl J.
- Au milieu, des onglets. Glissez-en un vers un bord de la page, ou faites Ctrl \, pour avoir deux notes côte à côte.

F6 passe d'une partie à la suivante sans la souris.

## La palette

Ctrl K trouve une note, une image ou n'importe quel fichier par un bout de son nom. Entrée l'ouvre, Ctrl Entrée l'ouvre dans un nouvel onglet. La dernière ligne crée la note quand aucune ne porte ce nom.

| Vous tapez d'abord | Trouve |
|---|---|
| rien | les notes et les fichiers |
| `>` | les commandes |
| `#` | les tags |
| `@` | les titres de la note |
| `/` | les lignes de toutes les notes |

## Écrire et lire

En mode Live, la note a l'aspect qu'elle aura à la lecture et vous écrivez dedans. Les marques de Markdown ne se montrent qu'autour du curseur. Le mode Édition montre la note telle qu'elle est dans le fichier, avec ses marques. En mode Lecture, rien ne change par erreur. Ctrl E passe de l'écriture à la lecture et inversement. Alt Entrée ouvre le lien sous le curseur.

- Pointez un bloc : la poignée à côté le déplace, et le `+` en ajoute un dessous. Plusieurs blocs sélectionnés se déplacent ensemble.
- Les tableaux s'écrivent case par case, les formules et les diagrammes s'affichent sous leur code pendant que vous tapez.
- Une image collée va dans le dossier des pièces jointes, avec un lien au curseur.

Focus enregistre un instant après votre dernière lettre. Quand un autre programme a changé la note, les deux changements sont gardés s'ils portent sur des lignes différentes. Sinon, une barre demande quel texte reste, ou garde les deux.

> [!note] Revenir en arrière
> Ctrl Z annule, même après un enregistrement. Les versions d'une note remontent plus loin : clic droit sur son onglet, puis Versions. Vous pouvez reprendre toute une version, ou seulement certains de ses changements.
