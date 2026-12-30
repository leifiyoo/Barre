//! Model state that spans multiple user actions.

use super::*;

#[test]
fn the_statistics_switch_survives_lock_and_reset_but_consent_does_not_survive_reset() {
    let mut model = model(DemoState::Normal);
    model.statistics = true;
    model.settings.share_statistics = Some(true);
    model.apply(Event::Locked);
    model.apply(Event::Unlocked);
    assert!(model.statistics);
    assert_eq!(model.settings.share_statistics, Some(true));
    model.apply(Event::StartedOver);
    assert!(model.statistics);
    assert_eq!(model.settings.share_statistics, None);
}

#[test]
fn separate_rows_in_one_thread_stay_separate_targets() {
    let mut model = model(DemoState::Normal);
    let line = model
        .rows
        .iter()
        .find(|row| !row.others.is_empty())
        .unwrap()
        .clone();
    model.open(line.id);
    settle(&mut model);
    model.settings.conversations = false;
    model.rows = model.conversation.clone();
    let ids: Vec<_> = model.rows.iter().map(|row| row.id).take(2).collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(model.single(&ids), ids);
}

#[test]
fn bulk_targets_keep_input_order_and_messages_outside_the_view() {
    let model = model(DemoState::Normal);
    let line = model
        .rows
        .iter()
        .find(|row| !row.others.is_empty())
        .unwrap();
    let outside = MessageId(999_999);
    let expected: Vec<_> = [outside, line.id]
        .into_iter()
        .chain(line.others.iter().copied())
        .collect();
    assert_eq!(model.whole(&[outside, line.id]), expected);
    assert!(model.whole(&[]).is_empty());
}
