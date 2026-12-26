//! Puts pictures on paper with the print dialog of Windows. Its printer
//! "Microsoft Print to PDF" saves them as a file instead.

use std::ffi::c_void;

use thiserror::Error;
use windows::Win32::Foundation::{GlobalFree, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteDC, GetDeviceCaps, HALFTONE, HDC,
    HORZRES, LOGPIXELSX, LOGPIXELSY, SRCCOPY, SetBrushOrgEx, SetStretchBltMode, StretchDIBits,
    VERTRES,
};
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, PD_ENABLEPRINTHOOK, PD_NOPAGENUMS, PD_NOSELECTION, PD_RETURNDC,
    PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGW, PrintDlgW,
};
use windows::Win32::UI::WindowsAndMessaging::WM_INITDIALOG;
use windows::core::PCWSTR;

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
    #[error("Windows could not open the print dialog.")]
    Dialog,
    #[error("The printer did not take the message.")]
    Printer,
}

/// Asks for a printer and prints. `owner` is the window that the dialog belongs
/// to. `sheets` gets the size of the room on a sheet and says what goes on each.
/// That room has the shape `shape`, width and height, on any paper. False if the user closed the dialog.
///
/// Blocks until the dialog is closed, so it needs a thread of its own.
pub fn print(
    owner: isize,
    name: &str,
    pictures: &[Picture<'_>],
    shape: (u32, u32),
    sheets: impl FnOnce(u32, u32) -> Vec<Vec<Part>>,
) -> Result<bool, PrintError> {
    // SAFETY: Nothing is passed in. Drivers that save a file need it.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let done = ask(owner).and_then(|printer| match printer {
        Some(printer) => send(&printer, name, pictures, shape, sheets).map(|()| true),
        None => Ok(false),
    });
    if com.is_ok() {
        // SAFETY: Pairs with the successful call above, on the same thread.
        unsafe { CoUninitialize() };
    }
    done
}

/// The device of the chosen printer.
struct Printer(HDC);

impl Drop for Printer {
    fn drop(&mut self) {
        // SAFETY: The dialog made it for us, and it is deleted only here. Fails
        // only for a handle that is not one.
        let _ = unsafe { DeleteDC(self.0) };
    }
}

/// Leaves the dialog as it is. It only has to be there.
unsafe extern "system" fn untouched(_: HWND, message: u32, _: WPARAM, _: LPARAM) -> usize {
    // At the start "true" lets Windows choose what has the focus.
    usize::from(message == WM_INITDIALOG)
}

fn ask(owner: isize) -> Result<Option<Printer>, PrintError> {
    let mut dialog = PRINTDLGW {
        lStructSize: size_of::<PRINTDLGW>() as u32,
        hwndOwner: HWND(owner as *mut c_void),
        // With a hook Windows 11 shows the classic dialog. The new one has a
        // large pane that only says that this app has no preview.
        Flags: PD_RETURNDC
            | PD_NOPAGENUMS
            | PD_NOSELECTION
            | PD_USEDEVMODECOPIESANDCOLLATE
            | PD_ENABLEPRINTHOOK,
        lpfnPrintHook: Some(untouched),
        nCopies: 1,
        ..Default::default()
    };
    // SAFETY: The structure says its own size and lives through the call.
    let chosen = unsafe { PrintDlgW(&mut dialog) }.as_bool();
    // The settings of the printer are not kept.
    for memory in [dialog.hDevMode, dialog.hDevNames] {
        if !memory.is_invalid() {
            // SAFETY: The dialog allocated it for us. Fails only if it did not.
            let _ = unsafe { GlobalFree(Some(memory)) };
        }
    }
    if chosen && !dialog.hDC.is_invalid() {
        return Ok(Some(Printer(dialog.hDC)));
    }
    // SAFETY: Takes nothing. Zero means that the user closed the dialog.
    match unsafe { CommDlgExtendedError() }.0 {
        0 => Ok(None),
        _ => Err(PrintError::Dialog),
    }
}

fn send(
    printer: &Printer,
    name: &str,
    pictures: &[Picture<'_>],
    shape: (u32, u32),
    sheets: impl FnOnce(u32, u32) -> Vec<Vec<Part>>,
) -> Result<(), PrintError> {
    let device = printer.0;
    // SAFETY: A device that the dialog made, and a number of the list of Windows.
    let caps = |what| unsafe { GetDeviceCaps(Some(device), what) };
    let (across, down) = (caps(HORZRES), caps(VERTRES));
    let (dots_x, dots_y) = (caps(LOGPIXELSX).max(1), caps(LOGPIXELSY).max(1));
    // 15 mm on each side.
    let (margin, top) = (dots_x * 3 / 5, dots_y * 3 / 5);
    let room = u32::try_from(across - 2 * margin).map_err(|_| PrintError::Printer)?;
    let height = u32::try_from(down - 2 * top).map_err(|_| PrintError::Printer)?;
    // Some printers have more dots in one direction, so the sheet is measured in
    // dots across.
    let tall = |units: u32| (i64::from(units) * i64::from(dots_y) / i64::from(dots_x)) as i32;
    let square = (i64::from(height) * i64::from(dots_x) / i64::from(dots_y)) as u32;
    // As wide as fits without making the sheet higher than the paper.
    let (wide, high) = (u64::from(shape.0.max(1)), u64::from(shape.1.max(1)));
    let width = u64::from(room).min(u64::from(square) * wide / high);
    let width = u32::try_from(width).map_err(|_| PrintError::Printer)?;
    let left = margin + ((room - width) / 2) as i32;
    let square = u32::try_from(u64::from(width) * high / wide).map_err(|_| PrintError::Printer)?;
    let sheets = sheets(width, square);
    if sheets.is_empty() {
        return Err(PrintError::Printer);
    }
    let title: Vec<u16> = name.encode_utf16().take(200).chain([0]).collect();
    let document = DOCINFOW {
        cbSize: size_of::<DOCINFOW>() as i32,
        lpszDocName: PCWSTR(title.as_ptr()),
        ..Default::default()
    };
    // SAFETY: The name is ended by a zero and lives through the call.
    if unsafe { StartDocW(device, &document) } <= 0 {
        // Also when the user closes the dialog that asks for the file.
        return Err(PrintError::Printer);
    }
    let done = sheets.iter().try_for_each(|sheet| {
        // SAFETY: The device is in a document.
        if unsafe { StartPage(device) } <= 0 {
            return Err(PrintError::Printer);
        }
        // SAFETY: The device is in a page.
        unsafe { SetStretchBltMode(device, HALFTONE) };
        // SAFETY: Belongs to the mode above. The old origin is not wanted.
        let _ = unsafe { SetBrushOrgEx(device, 0, 0, None) };
        for part in sheet {
            let place = [left, top + tall(part.top), width as i32, tall(part.height)];
            let picture = pictures.get(part.picture).ok_or(PrintError::Printer)?;
            draw(device, *picture, part, place)?;
        }
        // SAFETY: The device is in a page.
        match unsafe { EndPage(device) } > 0 {
            true => Ok(()),
            false => Err(PrintError::Printer),
        }
    });
    if done.is_err() {
        // SAFETY: The device is in a document.
        unsafe { AbortDoc(device) };
        return done;
    }
    // SAFETY: The device is in a document.
    match unsafe { EndDoc(device) } > 0 {
        true => Ok(()),
        false => Err(PrintError::Printer),
    }
}

fn draw(
    device: HDC,
    picture: Picture<'_>,
    part: &Part,
    [x, y, width, height]: [i32; 4],
) -> Result<(), PrintError> {
    let line = picture.width as usize * 4;
    let start = part.from as usize * line;
    let length = part.rows as usize * line;
    let rows = picture.rgba.get(start..start.saturating_add(length));
    let mut pixels = rows.ok_or(PrintError::Printer)?.to_vec();
    // Windows wants blue first.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: picture.width as i32,
            // Negative: the first row is the top one.
            biHeight: -(part.rows as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: `pixels` holds exactly the rows that `info` describes, four bytes
    // for each pixel, and both live through the call.
    let drawn = unsafe {
        StretchDIBits(
            device,
            x,
            y,
            width,
            height,
            0,
            0,
            picture.width as i32,
            part.rows as i32,
            Some(pixels.as_ptr().cast()),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        )
    };
    match drawn > 0 {
        true => Ok(()),
        false => Err(PrintError::Printer),
    }
}
