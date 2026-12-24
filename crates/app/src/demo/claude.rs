//! Answers as Claude would give them. Nothing is asked.

use barre_core::protocol::Question;

/// Words that only one mail has, and its summary.
const SUMMARIES: [(&str, &str); 4] = [
    (
        "8:14",
        "The train tickets are booked, with seats in the quiet car.\n\
         - Be on platform 6 at 8:14, and change once",
    ),
    (
        "three greens we print",
        "Mia brings the paper samples to the studio on Thursday. The heavier stock takes ink \
         better than the last batch.\n\
         - Say whether ten o'clock still works\n\
         - Choose one of the three greens\n\
         - Decide whether the cover gets a fold",
    ),
    (
        "Only until Sunday",
        "Alder & Pine sells winter coats for up to 40% less until Sunday, online and in its shops.",
    ),
    (
        "Window or aisle",
        "Ada wants to book the train tonight.\n- Say whether you want a window or an aisle seat",
    ),
];

pub fn answer(question: &Question) -> String {
    match question {
        Question::Summary { text, .. } => SUMMARIES
            .iter()
            .find(|(words, _)| text.contains(words))
            .map_or_else(|| beginning(text), |(_, summary)| (*summary).into()),
        Question::Text { wish, text, .. } => match text.trim() {
            "" => format!("Hi,\n\n{}", wish.trim()),
            text => format!("Hi,\n\n{}\n\n{text}", wish.trim()),
        },
    }
}

/// The first two sentences.
fn beginning(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    words.split_inclusive(". ").take(2).collect()
}
