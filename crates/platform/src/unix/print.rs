//! There is no print dialog yet.

use thiserror::Error;

/// Red, green, blue and alpha, row by row from the top.
#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub width: u32,
    pub rgba: &'a [u8],
}

/// Some rows of one picture, as wide as the sheet.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub picture: usize,
    pub from: u32,
    pub rows: u32,
    /// From the top of the sheet, in the units of the sheet.
    pub top: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PrintError {
    #[error("Printing does not work on this system yet.")]
    Dialog,
    #[error("The printer did not take the message.")]
    Printer,
}

/// Always `PrintError::Dialog`.
pub fn print(
    _owner: isize,
    _name: &str,
    _pictures: &[Picture<'_>],
    _shape: (u32, u32),
    _sheets: impl FnOnce(u32, u32) -> Vec<Vec<Part>>,
) -> Result<bool, PrintError> {
    Err(PrintError::Dialog)
}
