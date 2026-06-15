//! sqlite-vec extension registration (D-03).
//!
//! Phase 0 loads the sqlite-vec loadable extension at connection open so the
//! co-located vector column shape lives in the SAME `.db` file. NO `vec0`
//! virtual-table / KNN query is issued in Phase 0 — this only reserves the
//! storage shape so Phase 2 semantic search is additive, not a migration.

/// Register the sqlite-vec loadable extension via the auto-extension hook.
///
/// Uses the verified `asg017/sqlite-vec` build via the `sqlite-vec` crate's
/// auto-extension hook so every connection opened AFTER this call has the
/// vector functions (and the `vec0` virtual-table module) available.
///
/// NOTE: `sqlite3_auto_extension` registers a hook that fires when a connection
/// is *opened* — it does NOT retroactively initialise an already-open handle.
/// Callers MUST therefore register before `Connection::open*` (see `Store::init`),
/// otherwise `vec0` is "no such module" on that connection.
pub fn register() -> Result<(), rusqlite::Error> {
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
    Ok(())
}
