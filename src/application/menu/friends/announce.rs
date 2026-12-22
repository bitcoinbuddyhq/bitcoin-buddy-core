use serde_json::{Map, Value, json};

use crate::adapters::sqlite::{Error, Write, decode_file, encode_file};
use crate::application::menu::{CONFIRM_ROWS, ENTER_OR_SKIP_ROWS, GO_BACK, ScreenText};
use crate::application::recipients;
use crate::domain::File;

const ANNOUNCEMENT_PROMPT: &str = "1/3 Enter the announcement.";

const FILE_MENU: &str = "2/3 Add a file? You can skip it.";

const FILE_PROMPT: &str = "2/3 Send the file.";

/// Each step holds what P2 entered before it.
#[derive(Debug)]
pub(super) enum Step {
    Announcement,
    FileMenu(String),
    File(String),
    Confirm(String, Option<File>),
}

pub(super) enum Next {
    Friends,
    Step(Step),
    /// The prompt repeats with `That was not accepted.` above it.
    Rejected(Step),
    /// The confirm's `1`: the announcement and its file.
    Announce(String, Option<File>),
}

impl Step {
    /// `text` is trimmed, and empty for a message with only a file.
    pub(super) fn answer(self, text: &str, files: &[File]) -> Next {
        Next::Step(match (self, text) {
            (Self::Announcement, "0") => return Next::Friends,
            (Self::Announcement, "") => return Next::Rejected(Self::Announcement),
            (Self::Announcement, _) => Self::FileMenu(text.to_owned()),
            (Self::FileMenu(_), "0") => Self::Announcement,
            (Self::FileMenu(announcement), "1") => Self::File(announcement),
            (Self::FileMenu(announcement), "2") => Self::Confirm(announcement, None),
            (Self::File(announcement) | Self::Confirm(announcement, _), "0") => {
                Self::FileMenu(announcement)
            }
            (Self::File(announcement), _) => match files.first() {
                Some(file) => Self::Confirm(announcement, Some(file.clone())),
                None => return Next::Rejected(Self::File(announcement)),
            },
            (Self::Confirm(announcement, file), "1") => return Next::Announce(announcement, file),
            (step @ (Self::FileMenu(_) | Self::Confirm(..)), _) => step,
        })
    }

    pub(super) fn show(&self, write: &Write<'_>) -> Result<ScreenText, Error> {
        Ok(match self {
            Self::Announcement => ScreenText::new(ANNOUNCEMENT_PROMPT, GO_BACK),
            Self::FileMenu(_) => ScreenText::new(FILE_MENU, ENTER_OR_SKIP_ROWS),
            Self::File(_) => ScreenText::new(FILE_PROMPT, GO_BACK),
            Self::Confirm(announcement, file) => {
                let file = file.as_ref().map_or_else(
                    || "No file".to_owned(),
                    |file| format!("File: {}", file.name),
                );
                let above = format!(
                    "3/3 Confirm this announcement.\n\
                     Announcement: {announcement}\n\
                     {file}\n\
                     Recipients: {}",
                    recipients(write)?.len()
                );
                ScreenText::new(above, CONFIRM_ROWS)
            }
        })
    }

    pub(super) fn stored(&self) -> String {
        let (name, announcement, file) = match self {
            Self::Announcement => ("announcement", None, None),
            Self::FileMenu(announcement) => ("file menu", Some(announcement), None),
            Self::File(announcement) => ("file", Some(announcement), None),
            Self::Confirm(announcement, file) => ("confirm", Some(announcement), file.as_ref()),
        };
        let mut stored = json!({ "screen": format!("Announce: {name}") });
        if let Some(announcement) = announcement {
            stored["announcement"] = json!(announcement);
        }
        if let Some(file) = file {
            stored["file"] = encode_file(file);
        }
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Map<String, Value> = serde_json::from_str(stored).ok()?;
        let text = |key: &str| Some(row.get(key)?.as_str()?.to_owned());
        let announcement = || text("announcement");
        Some(match text("screen")?.strip_prefix("Announce: ")? {
            "announcement" => Self::Announcement,
            "file menu" => Self::FileMenu(announcement()?),
            "file" => Self::File(announcement()?),
            "confirm" => {
                let file = match row.get("file") {
                    None => None,
                    Some(file) => Some(decode_file(file)?),
                };
                Self::Confirm(announcement()?, file)
            }
            _ => return None,
        })
    }
}
