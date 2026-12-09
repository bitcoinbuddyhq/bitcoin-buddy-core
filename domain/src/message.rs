use alloc::string::String;
use alloc::vec::Vec;

use crate::Sender;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub sender: Sender,
    pub text: Option<String>,
    /// In the order the message gives them.
    pub files: Vec<File>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// signal-cli's id for the copy it keeps on its own disk.
    pub id: String,
    pub name: String,
    pub content_type: String,
}

/// A file BB attaches to a send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The file a send carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendFile {
    /// Bytes BB made: a backup's file, which BB keeps in memory only.
    Made(Attachment),
    /// A file P2 sent in Note to Self, which signal-cli holds under its id (ADR-0077).
    Held(File),
}
