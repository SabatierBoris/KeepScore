# Matches are stored as JSON files, not in SQLite

Each Match is one JSON file on the phone, holding its current state rather than a log of actions. Almost every feature works on one Match at a time, and reading every file for the Match list, name suggestions and Backups should be fast enough at the expected size (hundreds of Matches of a few KB, an estimate). In return, Backups share the same format, upgrade code and checksum, a damaged file costs only one Match, and no C code has to build reproducibly for F-Droid.

## Considered Options

- **SQLite with full tables**: transactions and queries, but table migrations plus a separate Backup format.
- **SQLite with one JSON document per Match**: transactions and a shared format, but still the C code, with little use of SQL.

## Consequences

- There are no transactions across Matches. An interrupted import can leave some Matches imported and others not, so importing the same Backup again must be safe.
- Every file carries a SHA-256 checksum to detect damage. A file edited by hand is therefore refused.
