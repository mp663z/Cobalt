//! Reads a finished shelf book back whole, with a 32 MiB ceiling.
//!
//! The assembly itself is [`kobo_sdk::blob::BlobAssembler`], shared with the
//! applications that read other shelf assets. Opening the bytes is
//! [`crate::BookView::open_bytes`], whose parse error is the only place a file
//! the device cannot read is reported.

pub use kobo_sdk::blob::{Refusal, Step, BLOB_READ_CHUNK as BOOK_READ_CHUNK};
use kobo_sdk::blob::BlobAssembler;
use kobo_sdk::{StoreRequest, StoreResult};

/// Largest book the reader will buffer: 32 MiB.
pub const MAX_BOOK_BYTES: usize = 32 * 1024 * 1024;

/// Collects one book blob, refusing anything over [`MAX_BOOK_BYTES`].
#[derive(Debug)]
pub struct BookAssembler(BlobAssembler);

impl BookAssembler {
    /// Starts collecting the shelf blob called `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self(BlobAssembler::new(name, MAX_BOOK_BYTES))
    }

    /// The first read to send.
    #[must_use]
    pub fn first(&self) -> StoreRequest {
        self.0.first()
    }

    /// Takes the runtime's answer to the last request sent.
    pub fn feed(&mut self, result: &StoreResult) -> Step {
        self.0.feed(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_ceiling_is_32_mib_and_a_larger_blob_is_refused() {
        let mut book = BookAssembler::new("b.epub");
        let over = StoreResult::ShelfRead {
            name: "b.epub".into(),
            offset: 0,
            bytes: vec![0; 16],
            size: u32::try_from(MAX_BOOK_BYTES + 1).unwrap(),
        };
        assert_eq!(book.feed(&over), Step::Refused(Refusal::TooLarge));
        assert_eq!(MAX_BOOK_BYTES, 33_554_432);
    }
}
