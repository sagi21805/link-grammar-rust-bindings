use std::marker::PhantomData;
use std::ptr::NonNull;

use link_grammar_sys as sys;

use crate::c_str_ext::CStrPtr;
use crate::english::{self, English};
use crate::internals_ext::{LinkInternals, LinkageInternals};
use crate::{Language, LinkLabel, LinkRelation, Sentence, Word};

/// One parse of a [`Sentence`](crate::Sentence). Its storage belongs to
/// the sentence, so it borrows the sentence, and dropping it frees
/// nothing.
pub struct Linkage<'s, L: Language = English> {
    raw: NonNull<sys::Linkage_s>,
    /// Blocks a reparse while a linkage lives.
    sentence: PhantomData<&'s Sentence<'s, L>>,
}

/// A labelled link between two words of a [`Linkage`]. `left` and
/// `right` index [`Linkage::words`].
#[derive(Debug, Clone, Copy)]
pub struct Link<R: LinkRelation = english::Relation> {
    /// The position of the word at the link's left end.
    pub left: usize,
    /// The position of the word at the link's right end.
    pub right: usize,
    /// The link's label, such as `MVp`.
    pub label: LinkLabel<R>,
}

impl<R: LinkRelation> Link<R> {
    /// The position of the word at the link's `side` end.
    pub fn word(&self, side: LinkSide) -> usize {
        match side {
            LinkSide::Left => self.left,
            LinkSide::Right => self.right,
        }
    }
}

/// An end of a [`Link`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkSide {
    /// The end at the left word.
    Left,
    /// The end at the right word.
    Right,
}

impl<'s, L: Language> Linkage<'s, L> {
    /// Wraps a handle from `linkage_create` for `sentence`. The borrow
    /// keeps `sentence` from being reparsed while the linkage lives.
    ///
    /// # Safety
    ///
    /// `raw` came from `linkage_create` for `sentence`.
    pub(crate) unsafe fn from_raw(
        raw: NonNull<sys::Linkage_s>,
        _sentence: &'s Sentence<'s, L>,
    ) -> Self {
        Self {
            raw,
            sentence: PhantomData,
        }
    }

    /// The words of the linkage, left wall first.
    pub fn words(&self) -> impl ExactSizeIterator<Item = Word<'_, L>> {
        (0..self.word_count()).map(|index| Word::new(index, self))
    }

    /// The links of the linkage.
    pub fn links(
        &self,
    ) -> impl ExactSizeIterator<Item = Link<L::Relation>> {
        self.internals().links().iter().map(|raw| Link {
            left: raw.lw.into(),
            right: raw.rw.into(),
            label: LinkLabel {
                relation: L::Relation::from_number(raw.link_type()),
                subscript: raw.subscript(),
            },
        })
    }

    /// The ASCII diagram link-parser prints, wrapped to `width` columns.
    pub fn diagram(&self, width: usize) -> String {
        let raw = unsafe {
            sys::linkage_print_diagram(self.as_raw(), false, width)
        };
        // SAFETY: `linkage_print_diagram` returns a NUL-terminated string,
        // which is freed once, after the copy.
        let diagram = unsafe { raw.cast_const().as_utf8() }.to_owned();
        unsafe { sys::linkage_free_diagram(raw) };
        diagram
    }

    /// The linkage's phrase structure as a one-line Penn tree, such as
    /// `(S (NP the dog.n) (VP ran.v-d) .)`. Its leaves are the words
    /// between the walls, in order, as link-grammar prints them, with
    /// `[` and `]` printed as `{` and `}`, or `None` when the dictionary
    /// has no constituent knowledge.
    pub fn constituent_tree(&self) -> Option<String> {
        let raw = unsafe {
            sys::linkage_print_constituent_tree(
                self.as_raw(),
                sys::ConstituentDisplayStyle_SINGLE_LINE,
            )
        };
        if raw.is_null() {
            return None;
        }
        // SAFETY: `raw` is a non-null NUL-terminated string, which is
        // freed once, after the copy.
        let tree = unsafe { raw.cast_const().as_utf8() }.to_owned();
        unsafe { sys::linkage_free_constituent_tree_str(raw) };
        Some(tree)
    }

    /// The word at `index`, such as a link's `left`.
    ///
    /// # Panics
    ///
    /// If `index` isn't below the word count.
    pub fn word(&self, index: usize) -> Word<'_, L> {
        assert!(
            index < self.word_count(),
            "word {index} is past the linkage's last word",
        );
        Word::new(index, self)
    }

    /// The printed form of the word at `index`, which is below the word
    /// count.
    pub(crate) fn printed_word(&self, index: usize) -> &str {
        // SAFETY: `index` is below the word count, and the word lives as
        // long as the linkage.
        unsafe { sys::linkage_get_word(self.as_raw(), index).as_utf8() }
    }

    /// How many words the linkage has, walls included.
    fn word_count(&self) -> usize {
        unsafe { sys::linkage_get_num_words(self.as_raw()) }
    }

    /// The handle the C API takes.
    pub(crate) fn as_raw(&self) -> sys::Linkage { self.raw.as_ptr() }
}
