// Compiles the vendored SQLite amalgamation together with the recover extension
// (ext/recover/sqlite3recover.c + dbdata.c), as the sqlite3 shell does for .recover.
fn main() {
    cc::Build::new()
        .files([
            "vendor/sqlite/sqlite3.c",
            "vendor/sqlite/sqlite3recover.c",
            "vendor/sqlite/dbdata.c",
        ])
        .include("vendor/sqlite")
        // The recover extension reads raw pages through the sqlite_dbpage virtual table.
        .define("SQLITE_ENABLE_DBPAGE_VTAB", None)
        .define("SQLITE_THREADSAFE", "1")
        .define("SQLITE_OMIT_LOAD_EXTENSION", None)
        .warnings(false)
        .compile("sqlite3recover");
    println!("cargo:rerun-if-changed=vendor/sqlite");
}
