//! An AI that is made up. Nothing is asked.

use barre_core::protocol::{Ai, AiLogin, AiModel, AiProvider, Question};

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

/// Every way works at once.
pub fn connected(login: &AiLogin) -> Ai {
    let provider = match login {
        AiLogin::ChatGpt => AiProvider::ChatGpt,
        AiLogin::ClaudeCode => AiProvider::ClaudeCode,
        AiLogin::OpenRouter => AiProvider::OpenRouter,
        AiLogin::Ollama => AiProvider::Ollama,
        AiLogin::Key(_) => AiProvider::Claude,
    };
    let mut models = provider.models();
    if models.is_empty() {
        models = AiProvider::OpenAi.models();
    }
    Ai {
        provider,
        account: matches!(login, AiLogin::ChatGpt).then(|| "nora@studio.example".into()),
        model: models
            .first()
            .map(|one: &AiModel| one.id.clone())
            .unwrap_or_default(),
        models,
    }
}

pub fn answer(question: &Question) -> String {
    match question {
        Question::Voice { spoken, open, .. } => mail_from(spoken, open.is_some()),
        Question::Summary { text, .. } => SUMMARIES
            .iter()
            .find(|(words, _)| text.contains(words))
            .map_or_else(|| beginning(text), |(_, summary)| (*summary).into()),
        Question::More { text, question, .. } => about(text, question),
        Question::Text { wish, text, .. } => match text.trim() {
            "" => format!("Hi,\n\n{}", wish.trim()),
            text => format!("Hi,\n\n{}\n\n{text}", wish.trim()),
        },
    }
}

/// Takes the word after "to" as the person, and the rest as the text.
fn mail_from(spoken: &str, open: bool) -> String {
    let words: Vec<_> = spoken.split_whitespace().collect();
    let at = words.iter().position(|word| *word == "to");
    let to = at.and_then(|at| words.get(at + 1));
    let to = to.map(|to| to.trim_end_matches([',', '.', ':']));
    let text: String = spoken
        .chars()
        .filter(|c| !matches!(c, '"' | '\\' | '\n'))
        .collect();
    let list = to.map(|to| format!("\"{to}\"")).unwrap_or_default();
    let reply = open && to.is_none();
    format!(
        "{{\"reply\": {reply}, \"to\": [{list}], \"subject\": \"A quick note\", \
         \"text\": \"Hi,\\n\\n{text}\"}}"
    )
}

/// The sentence that has the most words of the question.
fn about(text: &str, question: &str) -> String {
    let question = question.to_lowercase();
    let asked: Vec<_> = question
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 3)
        .collect();
    let hits = |sentence: &str| {
        let sentence = sentence.to_lowercase();
        asked
            .iter()
            .filter(|word| sentence.contains(**word))
            .count()
    };
    text.split_inclusive(['.', '?', '\n'])
        .map(str::trim)
        .filter(|sentence| hits(sentence) > 0)
        .max_by_key(|sentence| hits(sentence))
        .map_or_else(|| "The mail does not say that.".into(), str::to_owned)
}

/// The first two sentences.
fn beginning(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    words.split_inclusive(". ").take(2).collect()
}
