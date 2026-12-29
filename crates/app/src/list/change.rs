//! How the rows follow a change of the list: they close the gap of a mail that
//! left, make room for a new one, and come in one after the other in another view.

use std::rc::Rc;

use barre_core::protocol::{Row, View};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Task, Window, div,
};

use super::pane::now;
use super::{ListPane, row, short_date};
use crate::motion;
use crate::theme::ActiveLook;

/// Rows that are not on the first screen come without motion.
const FIRST: usize = 16;

#[derive(Default)]
pub struct Moving {
    /// Counts up, so that every change gets its own animation.
    turn: usize,
    change: Option<Change>,
    /// Ends the motion. Rows that scroll in later must not move.
    ends: Option<Task<()>>,
}

#[derive(Clone)]
enum Change {
    /// `first` fades where it was.
    Left {
        place: usize,
        count: usize,
        first: Box<Row>,
    },
    Came {
        place: usize,
        count: usize,
    },
    Another,
}

impl ListPane {
    pub(super) fn follow_change(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if Rc::ptr_eq(&model.rows, &self.before.1) {
            return;
        }
        let now = (model.view.clone(), model.rows.clone());
        let (view, before) = std::mem::replace(&mut self.before, now);
        self.moving.turn += 1;
        self.moving.change = change(&view, &before, &self.before.0, &self.before.1);
        let time = match self.moving.change {
            None => return,
            Some(Change::Another) => motion::in_turn_for(FIRST),
            Some(_) => motion::SWAP,
        };
        self.moving.ends = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(time).await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.moving.change = None;
                cx.notify();
            });
        }));
    }

    /// Lets a row take part in the change that is going on.
    pub(super) fn moved(
        &self,
        at: usize,
        row: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let turn = self.moving.turn;
        let id = |name: &str| SharedString::from(format!("{name}-{turn}-{at}"));
        let height = row::height(cx.look());
        match self.moving.change.clone() {
            Some(Change::Another) if at < FIRST => {
                motion::in_turn(div().child(row), id("turn"), at).into_any_element()
            }
            Some(Change::Came { place, count }) if at >= place + count => {
                let above = height * -(count as f32);
                motion::glide(div().child(row), id("room"), above).into_any_element()
            }
            Some(Change::Came { place, .. }) if at >= place => {
                motion::swap(div().child(row), id("new")).into_any_element()
            }
            Some(Change::Left {
                place,
                count,
                first,
            }) if at >= place => {
                let below = height * count as f32;
                let row = motion::glide(div().child(row), id("gap"), below);
                if at > place {
                    return row.into_any_element();
                }
                let date = short_date(first.date, now(), &self.zone);
                let ghost = row::row(&first, date, false, (at, 1), self.narrow, window, cx);
                let ghost = div().absolute().top_0().left_0().right_0().child(ghost);
                div()
                    .relative()
                    .child(motion::close(ghost, id("left")))
                    .child(row)
                    .into_any_element()
            }
            _ => row,
        }
    }
}

fn change(view: &View, before: &[Row], view_now: &View, now: &[Row]) -> Option<Change> {
    // Results change with every letter that is typed.
    if matches!(view_now, View::Search(_)) {
        return None;
    }
    if view != view_now || before.is_empty() {
        return (!now.is_empty()).then_some(Change::Another);
    }
    if let Some((place, count)) = room(before, now) {
        return Some(Change::Came { place, count });
    }
    let (place, count) = gap(before, now)?;
    let first = Box::new(before.get(place)?.clone());
    Some(Change::Left {
        place,
        count,
        first,
    })
}

/// More than this is a jump and not a gap.
const MOST: usize = 8;

/// Finds the place where rows came in between the others.
fn room(before: &[Row], now: &[Row]) -> Option<(usize, usize)> {
    gap(now, before)
}

/// Finds one gap between the rows of before and now. `None` if anything else
/// changed too.
fn gap(before: &[Row], now: &[Row]) -> Option<(usize, usize)> {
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
    use barre_core::protocol::{AccountId, MessageId};

    use super::*;

    fn rows(ids: &[i64]) -> Vec<Row> {
        let row = |id: &i64| Row {
            id: MessageId(*id),
            account: AccountId(1),
            from: String::new(),
            address: String::new(),
            subject: String::new(),
            preview: String::new(),
            date: 0,
            unread: false,
            flagged: false,
            attachments: false,
            proven: false,
            muted: false,
            count: 1,
            others: Vec::new(),
            opens: MessageId(*id),
            wakes: None,
            unanswered: false,
            draft: false,
            summarized: false,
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
        assert_eq!(room(&before, &rows(&[9, 1, 2, 3, 4])), Some((0, 1)));
        assert_eq!(room(&before, &before), None);
        // Two gaps, another order, other mail.
        assert_eq!(gap(&before, &rows(&[2, 4])), None);
        assert_eq!(gap(&before, &rows(&[4, 1, 2])), None);
        assert_eq!(gap(&before, &rows(&[7, 8, 9])), None);
    }

    #[test]
    fn another_view_comes_in_and_typing_moves_nothing() {
        let (inbox, sent) = (View::AllInboxes, View::AllSent);
        let some = rows(&[1, 2]);
        let change =
            |view, before: &[Row], now, rows: &[Row]| super::change(view, before, now, rows);
        assert!(matches!(
            change(&inbox, &some, &sent, &some),
            Some(Change::Another)
        ));
        assert!(matches!(
            change(&inbox, &[], &inbox, &some),
            Some(Change::Another)
        ));
        assert!(change(&inbox, &some, &sent, &[]).is_none());
        let search = View::Search("mia".into());
        assert!(change(&inbox, &some, &search, &rows(&[1])).is_none());
    }
}
