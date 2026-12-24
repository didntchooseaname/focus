# Mode Ops

Le mode Ops tient les dossiers d'un test d'intrusion, d'un labo ou d'un examen. Il s'active dans les réglages, section Ops. Retour à [[index|l'aide]].

Tout est dans des notes ordinaires de votre coffre, qu'Obsidian lit aussi.

## Un engagement sur le disque

```text
<coffre>/<engagements>/<nom>/
  README.md                  type, statut, dates, périmètre, variables
  Journal.md                 une ligne par entrée
  Hosts/<hôte>.md            adresse, nom, système, statut, services
  Findings/<id>-<titre>.md   gravité, CVSS, statut, ce qu'il touche
  Loot/Credentials.md        tableau des identifiants
  Checklist.md               cases à cocher, par phase
  Evidence/                  captures
  Report.md                  fait à partir du reste
```

## Ce qu'il apporte

| Partie | Ce qu'elle fait |
|---|---|
| Engagement | créé depuis un type (externe, interne, web, red team, labo, examen), avec son périmètre et son échéance |
| Cible et variables | `RHOST`, `LHOST`, `DOMAIN` et d'autres : les blocs de code de vos notes montrent leurs valeurs, et les copient |
| Journal | une ligne au clavier avec Ctrl Maj J, avec l'heure et la cible |
| Hôtes | un tableau, l'import des résultats de nmap, une note par hôte |
| Constats | triés par gravité, avec un calculateur CVSS et les techniques ATT&CK |
| Identifiants | masqués tant que vous ne les montrez pas, copiés sans les montrer |
| Commandes | celles des blocs de code de vos propres notes, trouvées en quelques lettres, avec les valeurs en place |
| Rapport | une note faite à partir de l'engagement, exportée en PDF, en HTML ou vers SysReptor |

## Phases de la liste de contrôle

```mermaid
flowchart LR
  A[Cadrage] --> B[Collecte]
  B --> C[Analyse]
  C --> D[Preuves]
  D --> E[Nettoyage]
  E --> F[Débriefing]
```

> [!warning] Les identifiants sont en clair dans les notes
> Gardez le coffre sur un disque chiffré, et lisez [[connect-an-agent|Brancher un agent]] avant de laisser un outil le lire. L'assistant les reçoit masqués : voir [[ai-and-privacy|IA et confidentialité]].
