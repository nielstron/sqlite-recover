import sqlite3

import pytest

from sqlite_recover import recover, sqlite_version

PAGE = 4096


def make_db(path, n, index):
    c = sqlite3.connect(path)
    c.execute(f"pragma page_size={PAGE}")
    c.execute("create table t(id integer primary key, v text)")
    if index:
        c.execute("create index ix_t_v on t(v)")
    c.executemany("insert into t(v) values (?)", ((f"value {i:06d} " * 4,) for i in range(n)))
    c.commit()
    c.close()


def clobber(path, pgno):
    """Overwrite one page with foreign data, like the SD-card corruption that motivated this."""
    with open(path, "r+b") as f:
        f.seek((pgno - 1) * PAGE)
        f.write(b"\xff" * PAGE)


def rows(path):
    c = sqlite3.connect(path)
    try:
        return c.execute("select id, v from t order by id").fetchall()
    finally:
        c.close()


def intact(path):
    c = sqlite3.connect(path)
    try:
        return c.execute("pragma integrity_check").fetchall() == [("ok",)]
    except sqlite3.DatabaseError:
        return False
    finally:
        c.close()


def test_version():
    assert sqlite_version.startswith("3.")


def test_broken_index_loses_no_rows(tmp_path):
    src, dst = tmp_path / "src.db", tmp_path / "dst.db"
    make_db(src, 5000, index=True)
    expected = rows(src)
    c = sqlite3.connect(src)
    (root,) = c.execute("select rootpage from sqlite_master where name='ix_t_v'").fetchone()
    c.close()
    clobber(src, root)
    assert not intact(src)

    recover(src, dst)

    assert intact(dst)
    assert rows(dst) == expected


def test_broken_table_page_keeps_the_rest(tmp_path):
    src, dst = tmp_path / "src.db", tmp_path / "dst.db"
    make_db(src, 5000, index=False)
    expected = dict(rows(src))
    clobber(src, 10)  # a leaf page of t (page 1 is the schema, page 2 the root of t)

    recover(src, dst)

    got = dict(rows(dst))
    assert intact(dst)
    assert 0.9 * len(expected) < len(got) < len(expected)
    assert all(expected[k] == v for k, v in got.items())


def test_refuses_existing_destination(tmp_path):
    src, dst = tmp_path / "src.db", tmp_path / "dst.db"
    make_db(src, 10, index=False)
    dst.write_bytes(b"")
    with pytest.raises(FileExistsError):
        recover(src, dst)
