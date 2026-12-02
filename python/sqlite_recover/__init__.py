"""Recover data from corrupt SQLite databases with SQLite's recover extension.

This is what the sqlite3 shell's ``.recover`` command runs. The SQLite library is
compiled into this package (see ``sqlite_version``), independent of Python's
``sqlite3`` module.
"""

from os import PathLike, fspath
from pathlib import Path

from ._sqlite_recover import recover as _recover
from ._sqlite_recover import sqlite_version

__all__ = ["recover", "sqlite_version"]


def recover(
    src: str | PathLike[str],
    dst: str | PathLike[str],
    *,
    lost_and_found: str | None = "lost_and_found",
    freelist_corrupt: bool = False,
    rowids: bool = True,
    slow_indexes: bool = False,
) -> None:
    """Recover as much as possible of database ``src`` into the new database ``dst``.

    ``src`` is opened read-write, so a hot journal or WAL next to it is applied: pass a
    copy, never a database that is in use, and never one that another SQLite library in
    this process has open (closing it would drop that library's POSIX locks).

    ``lost_and_found`` names the table that collects rows of pages that cannot be
    attributed to a table (``None`` disables it). The other options map to
    SQLITE_RECOVER_FREELIST_CORRUPT, SQLITE_RECOVER_ROWIDS and SQLITE_RECOVER_SLOWINDEXES.
    Raises RuntimeError with SQLite's message if recovery fails.
    """
    dst = fspath(dst)
    if Path(dst).exists():
        raise FileExistsError(dst)
    _recover(
        fspath(src),
        dst,
        lost_and_found=lost_and_found,
        freelist_corrupt=freelist_corrupt,
        rowids=rowids,
        slow_indexes=slow_indexes,
    )
