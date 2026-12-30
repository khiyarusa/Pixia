# Pixia data extensions

Extensions are data-only JSON files (no executable code). They declare a
schemaVersion, version, licence/source, and one allowed mutating tool call.
Installing previews permissions and goes through the Command Bus confirmation
gate; unlicensed or unknown tools are rejected. Rollback is one Undo or
removing the recorded note.
