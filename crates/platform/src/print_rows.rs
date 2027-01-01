//! A Windows DIB must describe exactly the memory passed to the printer.

pub(crate) struct Rows<'a> {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) rgba: &'a [u8],
}

pub(crate) fn checked(buffer: &[u8], width: u32, first: u32, count: u32) -> Option<Rows<'_>> {
    let width = i32::try_from(width).ok().filter(|n| *n > 0)?;
    let height = i32::try_from(count).ok().filter(|n| *n > 0)?;
    let stride = usize::try_from(width).ok()?.checked_mul(4)?;
    let start = usize::try_from(first).ok()?.checked_mul(stride)?;
    let length = usize::try_from(count).ok()?.checked_mul(stride)?;
    let rgba = buffer.get(start..start.checked_add(length)?)?;
    Some(Rows {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_nonempty_rows_go_to_the_printer() {
        let pixels = [0, 1, 2, 3, 4, 5, 6, 7];
        let second = checked(&pixels, 1, 1, 1).unwrap();
        assert_eq!((second.width, second.height), (1, 1));
        assert_eq!(second.rgba, [4, 5, 6, 7]);
        assert!(checked(&pixels, 1, 1, 2).is_none());
        assert!(checked(&pixels, 1, 0, 0).is_none());
        assert!(checked(&pixels, 0, 0, 1).is_none());
    }
}
