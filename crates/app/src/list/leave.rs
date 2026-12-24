use barre_core::protocol::Row;

/// Rows that just left the list, so that the others can close the gap.
#[derive(Clone)]
pub struct Leaving {
    /// Counts up, so that every gap gets its own animation.
    pub turn: usize,
    pub place: usize,
    pub count: usize,
    /// Fades where it was.
    pub first: Row,
}

/// More than this is a jump and not a gap.
const MOST: usize = 8;

/// Finds one gap between the rows of before and now. `None` if anything else
/// changed too.
pub fn gap(before: &[Row], now: &[Row]) -> Option<(usize, usize)> {
    let count = before.len().checked_sub(now.len())?;
    if count == 0 || count > MOST {
        return None;
    }
    let same = |(a, b): &(&Row, &Row)| a.id == b.id;
    let place = before.iter().zip(now).take_while(same).count();
    let rest = before.get(place + count..)?;
    let closed = rest.len() == now.len() - place
        && rest
            .iter()
            .zip(now.get(place..)?)
            .all(|(a, b)| a.id == b.id);
    closed.then_some((place, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use barre_core::protocol::MessageId;

    fn rows(ids: &[i64]) -> Vec<Row> {
        let row = |id: &i64| Row {
            id: MessageId(*id),
            from: String::new(),
            address: String::new(),
            subject: String::new(),
            preview: String::new(),
            date: 0,
            unread: false,
            flagged: false,
            attachments: false,
            proven: false,
            count: 1,
            others: Vec::new(),
            opens: MessageId(*id),
        };
        ids.iter().map(row).collect()
    }

    #[test]
    fn one_gap_is_found_and_everything_else_is_a_jump() {
        let before = rows(&[1, 2, 3, 4]);
        assert_eq!(gap(&before, &rows(&[1, 3, 4])), Some((1, 1)));
        assert_eq!(gap(&before, &rows(&[3, 4])), Some((0, 2)));
        assert_eq!(gap(&before, &rows(&[1, 2, 3])), Some((3, 1)));
        assert_eq!(gap(&before, &rows(&[])), Some((0, 4)));
        assert_eq!(gap(&before, &before), None);
        assert_eq!(gap(&before, &rows(&[1, 2, 3, 4, 5])), None);
        // Two gaps, another order, other mail.
        assert_eq!(gap(&before, &rows(&[2, 4])), None);
        assert_eq!(gap(&before, &rows(&[4, 1, 2])), None);
        assert_eq!(gap(&before, &rows(&[7, 8, 9])), None);
    }
}
