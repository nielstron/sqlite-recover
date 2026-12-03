# sqlite-recover

Python bindings for SQLite's [recovery extension](https://www.sqlite.org/recovery.html), the engine behind
the `sqlite3` shell's `.recover` command. Use it to salvage data from a corrupt database file without
needing the `sqlite3` command-line tool (for example inside the Home Assistant container).

```python
from sqlite_recover import recover

recover("corrupt-copy.db", "recovered.db")  # raises RuntimeError with SQLite's message on failure
```

`recover` reads every page of the source it can parse and writes the rows into a new database. Rows from pages that cannot be attributed to a table end up in a `lost_and_found`
table. The GIL is released while recovery runs. Keyword options:

| option | default | SQLite option |
|---|---|---|
| `lost_and_found` | `"lost_and_found"` (`None` to disable) | `SQLITE_RECOVER_LOST_AND_FOUND` |
| `freelist_corrupt` | `False` | `SQLITE_RECOVER_FREELIST_CORRUPT` |
| `rowids` | `True` | `SQLITE_RECOVER_ROWIDS` |
| `slow_indexes` | `False` | `SQLITE_RECOVER_SLOWINDEXES` |



## Caveats

- The source is opened read-write. It applies a hot journal next to the source and, on close deletes the WAL. To
  leave the source untouched, either work on a copy, or pass options via the URI:

  | source | WAL rows recovered | effect on source files |
  |---|---|---|
  | `"corrupt.db"` | yes | WAL is merged into the file and deleted |
  | `"file:corrupt.db?mode=ro"` | yes | unchanged; directory must be writable |
  | `"file:corrupt.db?immutable=1"` | no | unchanged, no locking; only if nothing else writes concurrently |

- The package compiles its own SQLite separate from Python's
  `sqlite3`. Never point it at a database that is open in the same process through another
  SQLite library: POSIX locks belong to the process, so closing this library's handle drops the other
  library's locks and can corrupt the database.

## Building

Wheels are built with [maturin](https://www.maturin.rs/). The SQLite amalgamation and `ext/recover`
sources are vendored in `vendor/sqlite`.

```bash
uv venv && uv pip install maturin && .venv/bin/maturin develop --release
```
