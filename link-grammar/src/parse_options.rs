use std::ffi::c_int;
use std::ptr::NonNull;
use std::sync::MutexGuard;

use link_grammar_sys as sys;

use crate::verbosity::{self, Verbosity};

/// link-grammar's options for parsing a [`Sentence`](crate::Sentence).
/// Start from [`default`](Self::default), link-grammar's own defaults, and
/// change options with the builder methods, as in
/// `ParseOptions::default().linkage_limit(10)`.
///
/// One value can parse many sentences. A parse writes the dictionary's
/// `max-disjunct-cost` into options that don't set a
/// [disjunct cost](Self::disjunct_cost), so use one value per dictionary.
pub struct ParseOptions {
    /// A parse writes into the options it reads, so the pointer keeps the
    /// type from being shared or sent between threads.
    raw: NonNull<sys::Parse_Options_s>,
}

impl Default for ParseOptions {
    /// link-grammar's defaults, which are a linkage limit of 100, the
    /// dictionary's `max-disjunct-cost`, and no unlinked words.
    fn default() -> Self { Self::with_verbosity(&verbosity::current()) }
}

impl ParseOptions {
    /// Default options at `verbosity`, which also becomes link-grammar's
    /// global level.
    pub(crate) fn with_verbosity(
        verbosity: &MutexGuard<'_, Verbosity>,
    ) -> Self {
        // SAFETY: `parse_options_create` takes no arguments.
        let raw = unsafe { sys::parse_options_create() };
        let options = Self {
            raw: NonNull::new(raw).expect(
                "parse_options_create only fails when malloc does",
            ),
        };
        options.apply_verbosity(verbosity);
        options
    }

    /// The handle the C API takes.
    pub(crate) fn as_raw(&self) -> sys::Parse_Options { self.raw.as_ptr() }

    /// Sets the most linkages a parse extracts, which is 100 by default.
    /// When a sentence has more, the parse keeps this many of the cheapest
    /// linkages that pass post-processing. It tries up to 150 linkages per
    /// linkage of the limit, cheapest first. If too few of them pass, it
    /// fills the rest from 20 random picks per linkage of the limit, which
    /// are the same on every run. The first linkage is then the best one
    /// kept, but a cheaper one may exist. The time and memory of the
    /// slowest parses grow with the limit.
    pub fn linkage_limit(self, limit: usize) -> Self {
        unsafe {
            sys::parse_options_set_linkage_limit(
                self.as_raw(),
                saturating_c_int(limit),
            )
        };
        self
    }

    /// Sets the highest cost a disjunct may have. Lower values prune more
    /// of the search, but rarer constructions can fail to link and the
    /// best linkage can change. By default, the dictionary's
    /// `max-disjunct-cost` applies, which is 10 for English, higher than
    /// any English disjunct costs.
    pub fn disjunct_cost(self, cost: f32) -> Self {
        unsafe {
            sys::parse_options_set_disjunct_cost(self.as_raw(), cost)
        };
        self
    }

    /// Sets the longest link, in words, that a parse considers.
    pub fn short_length(self, length: usize) -> Self {
        unsafe {
            sys::parse_options_set_short_length(
                self.as_raw(),
                saturating_c_int(length),
            )
        };
        self
    }

    /// Sets the fewest words a linkage may leave unlinked, which is zero
    /// by default.
    pub fn min_null_count(self, count: usize) -> Self {
        unsafe {
            sys::parse_options_set_min_null_count(
                self.as_raw(),
                saturating_c_int(count),
            )
        };
        self
    }

    /// Sets the most words a linkage may leave unlinked, which is zero by
    /// default. Above zero, a sentence that cannot be fully linked still
    /// gets linkages, at the cost of a slower parse.
    pub fn max_null_count(self, count: usize) -> Self {
        unsafe {
            sys::parse_options_set_max_null_count(
                self.as_raw(),
                saturating_c_int(count),
            )
        };
        self
    }

    /// Writes `verbosity` into the options and into link-grammar's global
    /// level. A parse reapplies the level [`set_verbosity`] chose, as the
    /// options may be older than that call.
    ///
    /// [`set_verbosity`]: crate::set_verbosity
    pub(crate) fn apply_verbosity(
        &self,
        verbosity: &MutexGuard<'_, Verbosity>,
    ) {
        unsafe {
            sys::parse_options_set_verbosity(
                self.as_raw(),
                **verbosity as c_int,
            )
        };
    }
}

impl Drop for ParseOptions {
    fn drop(&mut self) {
        // SAFETY: `raw` came from `parse_options_create`.
        unsafe { sys::parse_options_delete(self.raw.as_ptr()) };
    }
}

/// `count` as the C API's `int`, saturating at `c_int::MAX`.
fn saturating_c_int(count: usize) -> c_int {
    c_int::try_from(count).unwrap_or(c_int::MAX)
}
