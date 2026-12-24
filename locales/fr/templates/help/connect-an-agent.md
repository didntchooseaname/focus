# Brancher un agent

Un agent comme Claude Code peut chercher, lire et, si vous le permettez, changer votre coffre. Il parle à `focus-mcp`, un programme livré avec Focus, par le Model Context Protocol. Retour à [[index|l'aide]].

```mermaid
flowchart LR
  A[Agent] --> B[focus-mcp]
  B --> C[Coffre]
  B --> D[Fenêtre de Focus, quand elle est ouverte]
```

## Le déclarer

Les réglages, section IA, ont la commande du coffre ouvert, avec un bouton qui la copie. Pour Claude Code, elle ressemble à ceci :

```text
claude mcp add --transport stdio --scope user focus -- focus-mcp --vault "$HOME/notes"
claude mcp list
```

## Lecture seule, ou avec changements

| Commande | L'agent peut |
|---|---|
| `focus-mcp --vault <path>` | chercher et lire |
| `focus-mcp --vault <path> --write` | aussi créer, changer, renommer et jeter des notes |

> [!warning] Avec `--write`, Focus ne demande rien
> La seule question est celle que pose votre agent avant d'utiliser un outil. Donnez-le à un agent que vous laisseriez écrire dans le coffre, et gardez une copie du coffre.

## Ce qui sort de votre machine

Ce que l'agent lit va chez le fournisseur de l'agent, selon ses conditions. Les mots de passe et les empreintes d'un engagement sont masqués, sauf si la commande a `--reveal-secrets`. Une note qui ne doit jamais sortir n'a pas sa place dans un coffre qu'un agent lit.

## Dans la fenêtre

Quand Focus est ouvert, l'agent peut demander quelle note est affichée, en ouvrir une, chercher, et insérer du texte au curseur, dans un coffre auquel vous faites confiance. La barre du bas dit qu'un agent est passé. Les réglages, section IA, permettent de l'éteindre.
