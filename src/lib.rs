//! Thin binding to SQLite's recover extension (sqlite3recover.h).
//!
//! The SQLite library is compiled into this module, so it is a different SQLite
//! instance than the one Python's `sqlite3` module uses. Never point it at a database
//! file that another SQLite instance in the same process has open: closing our handle
//! drops that process's POSIX locks on the file.
use std::ffi::{CStr, CString, c_char, c_int, c_void};

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

#[repr(C)]
struct Sqlite3 {
    _private: [u8; 0],
}
#[repr(C)]
struct Sqlite3Recover {
    _private: [u8; 0],
}

const SQLITE_OK: c_int = 0;
const SQLITE_OPEN_READWRITE: c_int = 0x02;
const SQLITE_OPEN_URI: c_int = 0x40;
const SQLITE_RECOVER_LOST_AND_FOUND: c_int = 1;
const SQLITE_RECOVER_FREELIST_CORRUPT: c_int = 2;
const SQLITE_RECOVER_ROWIDS: c_int = 3;
const SQLITE_RECOVER_SLOWINDEXES: c_int = 4;

unsafe extern "C" {
    fn sqlite3_open_v2(
        filename: *const c_char,
        db: *mut *mut Sqlite3,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_close_v2(db: *mut Sqlite3) -> c_int;
    fn sqlite3_errmsg(db: *mut Sqlite3) -> *const c_char;
    fn sqlite3_libversion() -> *const c_char;
    fn sqlite3_recover_init(
        db: *mut Sqlite3,
        db_name: *const c_char,
        out_uri: *const c_char,
    ) -> *mut Sqlite3Recover;
    fn sqlite3_recover_config(p: *mut Sqlite3Recover, op: c_int, arg: *mut c_void) -> c_int;
    fn sqlite3_recover_run(p: *mut Sqlite3Recover) -> c_int;
    fn sqlite3_recover_errmsg(p: *mut Sqlite3Recover) -> *const c_char;
    fn sqlite3_recover_finish(p: *mut Sqlite3Recover) -> c_int;
}

fn cstr(s: *const c_char) -> String {
    unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
}

struct Options {
    lost_and_found: Option<CString>,
    freelist_corrupt: c_int,
    rowids: c_int,
    slow_indexes: c_int,
}

/// Runs the whole recovery with the GIL released. Returns SQLite's error message on failure.
fn run_recover(src: &CString, dst: &CString, mut opts: Options) -> Result<(), String> {
    unsafe {
        let mut db: *mut Sqlite3 = std::ptr::null_mut();
        let rc = sqlite3_open_v2(
            src.as_ptr(),
            &mut db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_URI,
            std::ptr::null(),
        );
        if rc != SQLITE_OK {
            let msg = cstr(sqlite3_errmsg(db));
            sqlite3_close_v2(db);
            return Err(format!("cannot open source database: {msg}"));
        }
        let p = sqlite3_recover_init(db, c"main".as_ptr(), dst.as_ptr());
        let laf = opts
            .lost_and_found
            .as_ref()
            .map_or(std::ptr::null_mut(), |s| s.as_ptr() as *mut c_void);
        sqlite3_recover_config(p, SQLITE_RECOVER_LOST_AND_FOUND, laf);
        sqlite3_recover_config(
            p,
            SQLITE_RECOVER_FREELIST_CORRUPT,
            &mut opts.freelist_corrupt as *mut c_int as *mut c_void,
        );
        sqlite3_recover_config(
            p,
            SQLITE_RECOVER_ROWIDS,
            &mut opts.rowids as *mut c_int as *mut c_void,
        );
        sqlite3_recover_config(
            p,
            SQLITE_RECOVER_SLOWINDEXES,
            &mut opts.slow_indexes as *mut c_int as *mut c_void,
        );
        let rc = sqlite3_recover_run(p);
        // The message belongs to the recover object, so copy it before finishing.
        let msg = if rc == SQLITE_OK {
            None
        } else {
            Some(cstr(sqlite3_recover_errmsg(p)))
        };
        let rc_finish = sqlite3_recover_finish(p);
        sqlite3_close_v2(db);
        match msg {
            Some(m) => Err(m),
            None if rc_finish != SQLITE_OK => Err(format!("recover finish failed ({rc_finish})")),
            None => Ok(()),
        }
    }
}

#[pyfunction]
#[pyo3(signature = (src, dst, *, lost_and_found=Some("lost_and_found".to_string()), freelist_corrupt=false, rowids=true, slow_indexes=false))]
fn recover(
    py: Python<'_>,
    src: String,
    dst: String,
    lost_and_found: Option<String>,
    freelist_corrupt: bool,
    rowids: bool,
    slow_indexes: bool,
) -> PyResult<()> {
    let src = CString::new(src)?;
    let dst = CString::new(dst)?;
    let opts = Options {
        lost_and_found: lost_and_found.map(CString::new).transpose()?,
        freelist_corrupt: freelist_corrupt as c_int,
        rowids: rowids as c_int,
        slow_indexes: slow_indexes as c_int,
    };
    py.detach(|| run_recover(&src, &dst, opts))
        .map_err(PyRuntimeError::new_err)
}

#[pymodule]
fn _sqlite_recover(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(recover, m)?)?;
    m.add("sqlite_version", cstr(unsafe { sqlite3_libversion() }))?;
    Ok(())
}
