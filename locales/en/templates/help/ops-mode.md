# Ops mode

Ops mode keeps the records of a penetration test, a lab or an exam. Turn it on in Settings, section Ops. Back to [[index|Help]].

Everything is in ordinary notes of your vault, which Obsidian reads too.

## An engagement on disk

```text
<vault>/<engagements>/<name>/
  README.md                  kind, status, dates, scope, variables
  Journal.md                 one line for each entry
  Hosts/<host>.md            address, name, system, status, services
  Findings/<id>-<title>.md   severity, CVSS, status, what it touches
  Loot/Credentials.md        table of the credentials
  Checklist.md               boxes to check, by phase
  Evidence/                  screenshots
  Report.md                  made from the rest
```

## What it gives

| Part | What it does |
|---|---|
| Engagement | made from a kind (external, internal, web, red team, lab, exam), with its scope and its deadline |
| Target and variables | `RHOST`, `LHOST`, `DOMAIN` and others: the code blocks of your notes show their values, and copy them |
| Journal | one line from the keyboard with Ctrl Shift J, with the time and the target |
| Hosts | a table, the import of nmap results, a note for each host |
| Findings | sorted by severity, with a CVSS calculator and ATT&CK techniques |
| Credentials | hidden until you show them, copied without showing |
| Commands | those of the code blocks of your own notes, found by a few letters, with the values in place |
| Report | one note made from the engagement, exported to PDF, HTML or SysReptor |

## Phases of the checklist

```mermaid
flowchart LR
  A[Scoping] --> B[Collection]
  B --> C[Analysis]
  C --> D[Evidence]
  D --> E[Cleanup]
  E --> F[Debrief]
```

> [!warning] Credentials are in clear in the notes
> Keep the vault on an encrypted disk, and read [[connect-an-agent|Connect an agent]] before a tool can read it. The assistant gets them hidden: see [[ai-and-privacy|AI and privacy]].
