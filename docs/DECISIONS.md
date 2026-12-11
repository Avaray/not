# DECISIONS.md — not

One entry per decision: title · Date · Context · Decision · Consequences.

### DEC-001 — Instrument note ranges

Date: 2026-12-11 · Context: the spec requires per-instrument note ranges but does not give them. Decision: scanner 60–96, glass 48–96, pluck 36–84, servo 36–72, chip 48–96, buzz 36–72, zap 48–108, thump 24–60. Consequences: values outside clamp with a warning; ranges can be retuned by ear later without format changes.

### DEC-002 — Name resolution order

Date: 2026-12-11 · Context: CLI names can mean a command or a melody. Decision: user command first, then user melody, then factory melody. Consequences: user files shadow factory names; `--render` and `--export` share the rule.

### DEC-003 — Data dir fallback

Date: 2026-12-11 · Context: `directories` may return no config dir on odd systems. Decision: fall back to the OS temp dir (`<temp>/not`). Consequences: the app always starts; such setups are rare and the temp dir is better than an error.

### DEC-004 — Schema errors vs range errors

Date: 2026-12-11 · Context: the spec says user data is clamped with a warning and never panics. Decision: values that parse but exceed limits are clamped with a warning; values that fail JSON parsing (wrong type, huge integers) make that file corrupt — config exits 3, library files are skipped with a warning. Consequences: simple structs, no raw/validated type split; imports stay strict either way.

### DEC-005 — Config repaired on disk

Date: 2026-12-11 · Context: the spec says user config "is repaired with a warning". Decision: `config.json` is rewritten (atomically) when repairs were needed; library files are repaired in memory only and normalized on next save. Consequences: config self-heals; user melody files are never rewritten behind their back.
