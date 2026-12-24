#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
trap 'kill "${listener:-}" 2> /dev/null || true; cleanup' EXIT
reads() { python3 -B "$(dirname "$0")/listener.py" "$run/bus" "$@"; }
reads listen > "$run/heard" 2>&1 &
listener=$!
shows() {
    local what=$1 line; shift
    for _ in $(seq 12); do
        reads tree > "$run/tree" 2>&1 || true
        for line in "$@"; do grep -q -- "$line" "$run/tree" || { sleep 0.3; continue 2; }; done
        echo "ok: $what"; return
    done
    echo "FAILED: $what"; grep -i "image\|paragraph" "$run/tree" | cut -c1-300; failed=1
}
wants() { mkdir -p "$FOCUS_CONFIG_DIR"; printf '{"appearance":{"theme":"%s"},"general":{"language":"%s"}}' "$1" "$2" > "$FOCUS_CONFIG_DIR/focus.json"; }
has_note() { { printf '# %s\n\n```mermaid\n' "$1"; cat; printf '```\n\nFin.\n'; } > "$vault/$1.md"; }

cat > "$vault/Schema.md" <<'NOTE'
# Schéma

```mermaid
flowchart LR
  A[Début] --> B{Question}
  B -->|oui| C[Faire]
  B -->|non| D["Voir [[Alpha]]"]
```

```mermaid
flowchart LR
  A[Sans fin --> 
```

Fin.
NOTE
has_note Echanges <<'NOTE'
sequenceDiagram
  title Une commande
  autonumber
  box Aqua La boutique
  participant S as Site
  participant E as Stock
  end
  actor C as Cliente
  C->>+S: Je commande [[Alpha|le livre]]
  S->>+E: En reste-t-il ?
  alt il en reste
    E-->>S: Oui, trois
    Note over S,E: Un exemplaire est mis de côté pendant une heure
  else il n'y en a plus
    E-->>-S: Non
  end
  loop chaque jour
    S->>S: Relire les commandes
  end
  rect rgb(255, 240, 200)
  S-->>-C: Un message
  end
NOTE
has_note Etats <<'NOTE'
stateDiagram-v2
  [*] --> Brouillon
  Brouillon --> Relecture : envoyé
  Relecture --> Brouillon : à revoir
  state Relecture {
    [*] --> Lu
    Lu --> Commente : une remarque
  }
  state choix <<choice>>
  Relecture --> choix
  choix --> Publie : accepté
  choix --> [*] : refusé
  note right of Brouillon : Visible de son auteur
  classDef fini fill:#2f6b3a
  class Publie fini
NOTE
has_note Types <<'NOTE'
classDiagram
  class Animal["Un [[Alpha|animal]]"] {
    <<abstract>>
    +String nom
    +List~int~ mesures
    +manger(Repas quoi) bool
  }
  namespace Maison {
    class Chien
    class Chat { +dormir() }
  }
  Animal <|-- Chien
  Animal <|-- Chat
  Chien "1" o-- "0..*" Jouet : perd
  Chat ..> Jouet : regarde
  note for Chat "Dort seize heures"
  style Jouet fill:#ffe9a8
NOTE
has_note Tables <<'NOTE'
erDiagram
  CLIENT ||--o{ COMMANDE : passe
  COMMANDE ||--|{ LIGNE : contient
  LIVRE }o..o| LIGNE : "est dans"
  CLIENT {
    int id PK "donné par la boutique"
    string nom
    string adresse
  }
  LIGNE {
    int commande PK, FK
    int livre FK
    int nombre
  }
NOTE
has_note Projet <<'NOTE'
gantt
  title Une version
  dateFormat YYYY-MM-DD
  excludes weekends
  section Dessin
  Croquis :done, c, 2024-03-04, 4d
  Relecture avec tous ceux qui ont un avis :active, r, after c, 3d
  section Construction
  Écrire :crit, e, after r, 8d
  Traduire :t, after r, 5d
  Livrer :milestone, after e, 0d
NOTE
has_note Semaine <<'NOTE'
pie showData title Une semaine
  "Écrire" : 38
  "Réunions et appels" : 9
  "Lire" : 5
  "Courrier" : 0.4
NOTE
has_note Idees <<'NOTE'
mindmap
  root((Le jardin))
    Légumes
      Tomates
      Haricots qui grimpent le long du mur au sud de la maison
      [[Alpha]]
    Fleurs
      (Roses)
      {{Tulipes}}
    Outils
      [Bêche]
      )Arrosoir(
NOTE
has_note Dates <<'NOTE'
timeline
  title La toile
  section Débuts
    1989 : Une proposition
    1991 : Première page : Premier serveur hors d'Europe
  section Croissance
    1995 : Des programmes dans les pages
    2004 : Des cartes et du courrier
NOTE
has_note Ecritures <<'NOTE'
mindmap
  root((الحديقة))
    الخضروات
      الطماطم والفاصوليا التي تتسلق الجدار الجنوبي
    花园里的花
      这是一个非常长的名字，没有空格，它必须分成几行才能放进方框里面。
    زهور
NOTE
has_note Fautes <<'NOTE'
gantt
  Construire : bientôt
NOTE
printf '\n```mermaid\npie\n  "Un" : deux\n```\n\n```mermaid\nsequenceDiagram\n  A->>B: x\n  loop sans fin\n```\n' >> "$vault/Fautes.md"

swaymsg -s "$ipc" output HEADLESS-1 resolution 1280x1240 > /dev/null
drawn() {
    open_note "$1"; type_in -M ctrl -k End -m ctrl -s 500
    shows "$1 is drawn in $theme, and heard" "$2"
    look "drawings-$1-$theme"
}
for theme in dark light; do
    wants "$theme" fr
    start "$vault"
    drawn Echanges "image .Une commande.*Je commande le livre"
    drawn Etats "image ..*Brouillon.*Visible de son auteur"
    drawn Types "image ..*Un animal.*Dort seize heures"
    drawn Tables "image ..*CLIENT.*donné par la boutique"
    drawn Projet "image .Une version.*Relecture avec tous"
    drawn Semaine "image .Une semaine.*(38).*Réunions et appels"
    drawn Idees "image .Le jardin.*Haricots qui grimpent le long du mur"
    drawn Dates "image .La toile.*Premier serveur hors d'Europe"
    drawn Ecritures "image ..*这是一个非常长的名字"
    drawn Schema "image ..*Voir Alpha"
    close
done
wants dark fr
start "$vault"
open_note Types
reads press link Alpha
type_in -s 600
look drawings-followed
shows "the name of a class leads to its note" "heading '' .*'# Alpha'\|heading '' .*'Alpha'"
open_note Fautes
type_in -M ctrl -k End -m ctrl -s 500
shows "a mistake says its line, and is heard" "paragraph .*Ligne 2 : une tâche" "paragraph .*Ligne 2 : une part" "paragraph .*La ligne 3 ouvre"
look drawings-faults
open_note Schema
type_in -M ctrl -k End -m ctrl -s 100 -s 20 ' Encore.' -s 2500
says "a note with diagrams is written" '^Fin\. Encore\.$' "$vault/Schema.md"
type_in -M ctrl -k e -m ctrl -s 900
look drawings-read
says "the diagrams stay as they were written" 'B -->|oui| C\[Faire\]' "$vault/Schema.md"
close
wants light ar
start "$vault"
drawn Ecritures "image ..*الحديقة"
look drawings-arabic
end
