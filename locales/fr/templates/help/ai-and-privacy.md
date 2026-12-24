# IA et confidentialité

L'assistant lit les notes que vous lui montrez, cherche dans le coffre et propose des changements. Il est éteint tant que vous n'avez pas choisi où il tourne. Retour à [[index|l'aide]].

## Où il tourne

- Sur votre machine : Ollama, LM Studio, vLLM ou un serveur qui parle comme OpenAI. Rien n'en sort.
- Chez un fournisseur : DeepSeek, OpenCode, OpenAI ou Anthropic, avec votre clé. La clé est gardée dans le trousseau de votre bureau, ou lue dans une variable comme `DEEPSEEK_API_KEY`. Elle n'est jamais dans les réglages ni dans un message.

## Ce qui est envoyé

Rien ne part tout seul. Une question part avec ce que vous voyez dans la liste au-dessus de sa zone de saisie : la note affichée, ce qui y est sélectionné, les notes que vous avez ajoutées avec `@`. Retirez ce qui doit rester. Quand le modèle cherche ou lit une note pour répondre, la conversation le montre et ce qu'il a lu part aussi.

```mermaid
flowchart LR
  A[Question et notes] --> B[Secrets masqués]
  B --> C[Modèle]
  C --> D[Réponse]
  D --> E[Secrets remis ici]
```

Avant l'envoi, les mots de passe, empreintes, clés et jetons sont remplacés par des marques comme `SECRET_1`, puis remis dans la réponse sur votre machine. Les réglages peuvent aussi masquer les adresses et les noms de machines.

> [!warning] Le masquage suit des motifs
> Un secret qui ressemble à des mots ordinaires est envoyé tel quel. Gardez hors de la conversation une note qui ne doit jamais sortir.

## Ce qu'il change

Rien sans votre accord. Un changement s'affiche en différence, avec Appliquer et Refuser, et il s'annule. Dans un coffre auquel vous ne faites pas confiance, l'assistant ne fait que lire.

Sélectionnez du texte, puis demandez : résumer, reformuler, corriger, traduire, expliquer, faire un diagramme. La réponse prend la place de la sélection une fois acceptée, va dessous, ou devient une note. Les actions se changent dans les réglages, section IA.

## Ce qui reste sur votre machine

Les conversations sont dans `~/.local/share/focus`, par coffre, sauf si les réglages disent de ne pas les garder. La [[search-syntax|recherche par le sens]] utilise un modèle de votre machine, sauf si vous choisissez un service en ligne dans les réglages et l'acceptez pour ce coffre.
