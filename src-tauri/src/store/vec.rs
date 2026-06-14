//! sqlite-vec extension registration (D-03).
//!
//! Phase 0 loads the sqlite-vec loadable extension at connection open so the
//! co-located vector column shape lives in the SAME `.db` file. NO `vec0`
//! virtual-table / KNN query is issued in Phase 0 — this only reserves the
//! storage shape so Phase 2 semantic search is additive, not a migration.

use rusqlite::Connection;

/// Register the sqlite-vec loadable extension on `conn`.
///
/// Uses the verified `asg017/sqlite-vec` build via the `sqlite-vec` crate's
/// auto-extension hook so every connection has the vector functions available.
pub fn register(conn: &Connection) -> Result<(), rusqlite::Error> {
    // SAFETY: sqlite_vec::sqlite3_vec_init points at the statically-linked,
    // pinned asg017 build shipped by the `sqlite-vec` crate (T-00-04).
    unsafe {
        rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(
                *mut rusqlite::ffi::sqlite3,
                *mut *mut std::os::raw::c_char,
                *const rusqlite::ffi::sqlite3_api_routines,
            ) -> std::os::raw::c_int,
        >(sqlite_vec::sqlite3_vec_init as *const ())));
    }
    // Touch the connection so the linker keeps the dependency and the
    // extension is initialised for this handle.
    let _ = conn;
    Ok(())
}
