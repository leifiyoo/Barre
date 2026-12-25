use serde::{Deserialize, Serialize};

/// Who answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AiProvider {
    /// With the ChatGPT plan of the user.
    ChatGpt,
    /// With the Claude plan of the user. Anthropic allows no other app to sign in
    /// with it, so Barre asks the Claude Code that the user installed.
    ClaudeCode,
    OpenRouter,
    /// On this computer.
    Ollama,
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiModel {
    pub id: String,
    pub name: String,
}

impl AiProvider {
    pub fn name(self) -> &'static str {
        match self {
            Self::ChatGpt => "ChatGPT",
            Self::ClaudeCode => "Claude Code",
            Self::OpenRouter => "OpenRouter",
            Self::Ollama => "Ollama",
            Self::Claude => "Claude",
            Self::OpenAi => "OpenAI",
            Self::Gemini => "Gemini",
        }
    }

    /// The user signs in with a browser, and never sees a key.
    pub fn signs_in(self) -> bool {
        matches!(self, Self::ChatGpt | Self::OpenRouter)
    }

    /// Who gives out keys that start like this.
    pub(super) fn of_key(key: &str) -> Option<Self> {
        let starts = [
            ("sk-ant-", Self::Claude),
            ("sk-or-", Self::OpenRouter),
            ("sk-", Self::OpenAi),
            ("AIza", Self::Gemini),
            ("AQ.", Self::Gemini),
        ];
        let found = starts.iter().find(|(start, _)| key.starts_with(start));
        found.map(|(_, provider)| *provider)
    }

    /// The first one is the usual one. Empty if the provider has to be asked.
    pub fn models(self) -> Vec<AiModel> {
        let all: &[(&str, &str)] = match self {
            Self::ChatGpt | Self::Ollama => &[],
            Self::ClaudeCode => &[
                ("opus", "Claude Opus"),
                ("sonnet", "Claude Sonnet"),
                ("haiku", "Claude Haiku"),
            ],
            Self::Claude => &[
                ("claude-opus-5-6", "Claude Opus 5.6"),
                ("claude-sonnet-5-6", "Claude Sonnet 5.6"),
                ("claude-haiku-5-5", "Claude Haiku 5.5"),
            ],
            Self::OpenAi => &[
                ("gpt-6.2-sol", "GPT-6.2 Sol"),
                ("gpt-6.3-astra", "GPT-6.3 Astra"),
                ("gpt-6-luna", "GPT-6 Luna"),
            ],
            Self::Gemini => &[
                ("gemini-helium", "Gemini Helium"),
                ("gemini-4-carbon", "Gemini 4 Carbon"),
            ],
            Self::OpenRouter => &[
                ("openrouter/auto", "Automatic"),
                ("anthropic/claude-opus-5.6", "Claude Opus 5.6"),
                ("anthropic/claude-sonnet-5.6", "Claude Sonnet 5.6"),
                ("openai/gpt-6.2-sol", "GPT-6.2 Sol"),
                ("google/gemini-helium", "Gemini Helium"),
                ("x-ai/grok-4.7", "Grok 4.7"),
                ("mistralai/mistral-large-4-0", "Mistral Large 4"),
                ("deepseek/deepseek-v4.1-flash", "DeepSeek V4.1 Flash"),
            ],
        };
        let model = |(id, name): &(&str, &str)| AiModel {
            id: (*id).into(),
            name: (*name).into(),
        };
        all.iter().map(model).collect()
    }
}
