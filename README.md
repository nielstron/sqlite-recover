# sqlite-recover

Python bindings for SQLite's [recovery extension](https://www.sqlite.org/recovery.html), the engine behind
the `sqlite3` shell's `.recover` command. Use it to salvage data from a corrupt database file without
needing the `sqlite3` command-line tool (for example inside the Home Assistant container).

```python
from sqlite_recover import recover

recover("corrupt-copy.db", "recovered.db")  # raises RuntimeError with SQLite's message on failure
```

`recover` reads every page of the source it can parse and writes the rows into a new database with the
original schema. Rows from pages that cannot be attributed to a table end up in the `lost_and_found`
table. Keyword options:

| option | default | SQLite option |
|---|---|---|
| `lost_and_found` | `"lost_and_found"` (`None` disables) | `SQLITE_RECOVER_LOST_AND_FOUND` |
| `freelist_corrupt` | `False` | `SQLITE_RECOVER_FREELIST_CORRUPT` |
| `rowids` | `True` | `SQLITE_RECOVER_ROWIDS` |
| `slow_indexes` | `False` | `SQLITE_RECOVER_SLOWINDEXES` |

The GIL is released while recovery runs.

## Caveats

- The source is opened read-only and never written. Rows still in a WAL next to it are recovered without
  checkpointing it; reading the WAL needs a `-shm` file, which SQLite creates, so the directory must be
  writable. A source with a hot rollback journal cannot be opened read-only: recover a copy without it.
- The package compiles its own SQLite (`sqlite_recover.sqlite_version`), separate from the one Python's
  `sqlite3` module uses. Never point it at a database that is open in the same process through another
  SQLite library: POSIX locks belong to the process, so closing this library's handle drops the other
  library's locks and can corrupt the database.

## Building

Wheels are built with [maturin](https://www.maturin.rs/). The SQLite amalgamation and `ext/recover`
sources (SQLite 3.54.1, public domain) are vendored in `vendor/sqlite`.

```bash
uv venv && uv pip install maturin && .venv/bin/maturin develop --release
```
