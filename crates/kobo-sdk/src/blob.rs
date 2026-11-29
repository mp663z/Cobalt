//! Reads a finished shelf blob back as one buffer, with a caller-chosen ceiling.
//!
//! A book on the shelf comes back in pieces of at most one frame. The reader
//! wants it whole, and the application must not buffer whatever size a blob
//! happens to be: the ceiling is judged from the size the first answer
//! reports, before a single byte is kept.
//!
//! The assembler is pure. The caller sends the request it returns, hands the
//! runtime's answer back, and repeats until it gets [`Step::Done`] or
//! [`Step::Refused`]. Opening the bytes is then
//! [`crate::BookView::open_bytes`], whose parse error is the only place a
//! file the device cannot read is reported.

use crate::{StoreError, StoreRequest, StoreResult};

/// How much each read asks for. A frame carries at most 256 KiB of a blob.
pub const BLOB_READ_CHUNK: u32 = 256 * 1024;

/// Why a book was not assembled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The blob is larger than the assembler's limit.
    TooLarge,
    /// There is no finished blob of that name.
    Missing,
    /// The runtime refused the read for another reason.
    Failed(StoreError),
    /// An answer did not match the request it was meant for: another blob,
    /// a different offset, a size that changed, or no progress.
    Inconsistent,
}

/// What to do next.
#[derive(Debug, Eq, PartialEq)]
pub enum Step {
    /// Send this request and feed the answer back.
    Read(StoreRequest),
    /// The whole blob.
    Done(Vec<u8>),
    /// Stop. Nothing is kept.
    Refused(Refusal),
}

/// Collects one blob.
#[derive(Debug)]
pub struct BlobAssembler {
    name: String,
    bytes: Vec<u8>,
    size: Option<usize>,
    limit: usize,
}

impl BlobAssembler {
    /// Starts collecting the shelf blob called `name`, refusing more than `limit` bytes.
    #[must_use]
    pub fn new(name: impl Into<String>, limit: usize) -> Self {
        Self {
            name: name.into(),
            bytes: Vec::new(),
            size: None,
            limit,
        }
    }

    /// The first read to send.
    #[must_use]
    pub fn first(&self) -> StoreRequest {
        self.request()
    }

    fn request(&self) -> StoreRequest {
        StoreRequest::ShelfRead {
            name: self.name.clone(),
            offset: u32::try_from(self.bytes.len()).unwrap_or(u32::MAX),
            length: BLOB_READ_CHUNK,
        }
    }

    /// Takes the runtime's answer to the last request sent.
    pub fn feed(&mut self, result: &StoreResult) -> Step {
        match result {
            StoreResult::Denied(StoreError::Missing) => Step::Refused(Refusal::Missing),
            StoreResult::Denied(error) => Step::Refused(Refusal::Failed(*error)),
            StoreResult::ShelfRead {
                name,
                offset,
                bytes,
                size,
            } => {
                let size = *size as usize;
                if *name != self.name
                    || *offset as usize != self.bytes.len()
                    || self.size.is_some_and(|known| known != size)
                {
                    return self.refuse(Refusal::Inconsistent);
                }
                if size > self.limit {
                    return self.refuse(Refusal::TooLarge);
                }
                self.size = Some(size);
                if self.bytes.len() + bytes.len() > size
                    || (bytes.is_empty() && self.bytes.len() < size)
                {
                    return self.refuse(Refusal::Inconsistent);
                }
                self.bytes.extend_from_slice(bytes);
                if self.bytes.len() == size {
                    Step::Done(std::mem::take(&mut self.bytes))
                } else {
                    Step::Read(self.request())
                }
            }
            _ => self.refuse(Refusal::Inconsistent),
        }
    }

    fn refuse(&mut self, refusal: Refusal) -> Step {
        self.bytes = Vec::new();
        Step::Refused(refusal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: usize = 32 * 1024 * 1024;

    fn answer(name: &str, offset: usize, whole: &[u8]) -> StoreResult {
        let end = (offset + BLOB_READ_CHUNK as usize).min(whole.len());
        StoreResult::ShelfRead {
            name: name.into(),
            offset: u32::try_from(offset).unwrap(),
            bytes: whole[offset..end].to_vec(),
            size: u32::try_from(whole.len()).unwrap(),
        }
    }

    #[test]
    fn a_multi_chunk_blob_comes_back_whole() {
        let whole: Vec<u8> = (0..600_000u32).map(|n| (n % 251) as u8).collect();
        let mut book = BlobAssembler::new("b.epub", LIMIT);
        let mut request = book.first();
        let mut reads = 0;
        loop {
            let StoreRequest::ShelfRead { offset, length, .. } = request else {
                panic!("a read");
            };
            assert_eq!(length, BLOB_READ_CHUNK);
            reads += 1;
            match book.feed(&answer("b.epub", offset as usize, &whole)) {
                Step::Read(next) => request = next,
                Step::Done(bytes) => {
                    assert_eq!(bytes, whole);
                    break;
                }
                Step::Refused(why) => panic!("refused: {why:?}"),
            }
        }
        assert_eq!(reads, 3);
    }

    #[test]
    fn a_blob_over_the_ceiling_is_refused_on_the_first_answer_with_nothing_kept() {
        let mut book = BlobAssembler::new("b.epub", LIMIT);
        let first = StoreResult::ShelfRead {
            name: "b.epub".into(),
            offset: 0,
            bytes: vec![0; 1024],
            size: u32::try_from(LIMIT + 1).unwrap(),
        };
        assert_eq!(book.feed(&first), Step::Refused(Refusal::TooLarge));
        assert!(book.bytes.is_empty());
        // Exactly at the ceiling is accepted.
        let mut book = BlobAssembler::new("b.epub", LIMIT);
        let edge = StoreResult::ShelfRead {
            name: "b.epub".into(),
            offset: 0,
            bytes: vec![0; 1024],
            size: u32::try_from(LIMIT).unwrap(),
        };
        assert!(matches!(book.feed(&edge), Step::Read(_)));
    }

    #[test]
    fn missing_and_other_refusals_are_distinguished() {
        let mut book = BlobAssembler::new("b.epub", LIMIT);
        assert_eq!(
            book.feed(&StoreResult::Denied(StoreError::Missing)),
            Step::Refused(Refusal::Missing)
        );
        assert_eq!(
            book.feed(&StoreResult::Denied(StoreError::Unwritable)),
            Step::Refused(Refusal::Failed(StoreError::Unwritable))
        );
    }

    #[test]
    fn mismatched_answers_are_refused() {
        let whole = vec![7u8; 300_000];
        let fresh = || BlobAssembler::new("b.epub", LIMIT);
        // Another blob.
        assert_eq!(
            fresh().feed(&answer("other", 0, &whole)),
            Step::Refused(Refusal::Inconsistent)
        );
        // Wrong offset.
        let mut book = fresh();
        assert!(matches!(book.feed(&answer("b.epub", 0, &whole)), Step::Read(_)));
        assert_eq!(
            book.feed(&answer("b.epub", 0, &whole)),
            Step::Refused(Refusal::Inconsistent)
        );
        // Size changed under us.
        let mut book = fresh();
        assert!(matches!(book.feed(&answer("b.epub", 0, &whole)), Step::Read(_)));
        let grown = vec![7u8; 400_000];
        assert_eq!(
            book.feed(&answer("b.epub", BLOB_READ_CHUNK as usize, &grown)),
            Step::Refused(Refusal::Inconsistent)
        );
        // No progress before the end.
        let mut book = fresh();
        let empty = StoreResult::ShelfRead {
            name: "b.epub".into(),
            offset: 0,
            bytes: Vec::new(),
            size: 10,
        };
        assert_eq!(book.feed(&empty), Step::Refused(Refusal::Inconsistent));
        // Not a read answer at all.
        assert_eq!(
            fresh().feed(&StoreResult::Shelf(Vec::new())),
            Step::Refused(Refusal::Inconsistent)
        );
    }

    #[test]
    fn an_empty_blob_is_done_at_once() {
        let mut book = BlobAssembler::new("b.epub", LIMIT);
        let empty = StoreResult::ShelfRead {
            name: "b.epub".into(),
            offset: 0,
            bytes: Vec::new(),
            size: 0,
        };
        assert_eq!(book.feed(&empty), Step::Done(Vec::new()));
    }
}
