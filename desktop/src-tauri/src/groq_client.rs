use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";

const MODELS: &[&str] = &[
    "google/gemma-3-4b-it:free",
    "google/gemma-3-12b-it:free",
    "liquid/lfm-2.5-1.2b-instruct:free",
];

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Msg>,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Serialize, Deserialize)]
struct Msg {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Msg,
}

pub async fn run(api_key: &str, text: &str, action: &str, extra: Option<&str>) -> Result<String> {
    let prompt = build_prompt(action, text, extra);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    for model in MODELS {
        let resp = client
            .post(API_URL)
            .header("Authorization", format!("Bearer {api_key}"))
            .header("Content-Type", "application/json")
            .header("HTTP-Referer", "https://spell.app")
            .header("X-Title", "Spell")
            .json(&ChatRequest {
                model: (*model).into(),
                messages: vec![Msg { role: "user".into(), content: prompt.clone() }],
                max_tokens: 256,
                temperature: 0.1,
            })
            .send()
            .await
            .context("OpenRouter request failed — check internet connection")?;

        let status = resp.status();
        if status.as_u16() == 429 || status.as_u16() == 503 { continue; }
        if !status.is_success() { continue; }

        let data: ChatResponse = resp.json().await.context("parse response")?;
        let raw = data.choices.into_iter().next()
            .map(|c| c.message.content)
            .unwrap_or_default();

        let cleaned = clean_output(&raw);
        if !cleaned.is_empty() {
            return Ok(cleaned);
        }
    }

    anyhow::bail!("All models unavailable right now. Try again in a moment.")
}

fn build_prompt(action: &str, text: &str, extra: Option<&str>) -> String {
    // One-shot example teaches the model the exact format we want
    let (task, example_in, example_out) = match action {
        "fix" => (
            "Fix grammar and spelling. Return only the corrected text, nothing else.",
            "i doesnt know what to do bro",
            "I don't know what to do, bro.",
        ),
        "rephrase" => (
            "Rephrase to be clearer and more natural. Return only the rephrased text, nothing else.",
            "the meeting was very very long and nobody understood",
            "The meeting dragged on and no one understood what was happening.",
        ),
        "translate" => {
            let lang = extra.unwrap_or("English");
            return format!(
                "Translate the TEXT into {lang}. Return only the translation, no breakdown, no explanation.\n\
                 Example:\n\
                 TEXT: hola como estas\n\
                 TRANSLATION: Hello, how are you?\n\n\
                 TEXT: {text}\n\
                 TRANSLATION:"
            );
        }
        "instruct" => {
            let instruction = extra.unwrap_or("improve the text");
            return format!(
                "Edit the TEXT with this instruction: {instruction}. Return only the edited text, nothing else.\n\
                 Example:\n\
                 INSTRUCTION: make it formal\n\
                 TEXT: hey wanna hang out tmrw?\n\
                 EDITED: Would you be available to meet tomorrow?\n\n\
                 INSTRUCTION: {instruction}\n\
                 TEXT: {text}\n\
                 EDITED:"
            );
        }
        _ => (
            "Fix grammar and spelling. Return only the corrected text.",
            "i doesnt know",
            "I don't know.",
        ),
    };

    format!(
        "{task}\n\
         Example:\n\
         TEXT: {example_in}\n\
         RESULT: {example_out}\n\n\
         TEXT: {text}\n\
         RESULT:"
    )
}

/// Strip everything the model adds beyond the actual answer.
fn clean_output(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() { return String::new(); }

    // Strip wrapping quotes
    let s = strip_wrapping_quotes(s);

    // Remove markdown bold: **text** → text
    let s_clean = remove_markdown_bold(s);
    let s = s_clean.trim();

    // Stop at lines that begin a "breakdown" / explanation section
    let stop_line_prefixes = [
        "breakdown", "explanation", "note:", "(note", "this is",
        "here's a", "here is a", "in this", "the text", "i've ",
        "i have ", "please note", "as you can", "* ", "- **",
    ];

    let mut result_lines: Vec<&str> = Vec::new();
    for line in s.lines() {
        let l = line.trim();
        let ll = l.to_lowercase();
        // Stop collecting if we hit a breakdown/explanation line
        if stop_line_prefixes.iter().any(|p| ll.starts_with(p)) {
            break;
        }
        // Skip pure meta lines anywhere
        let meta = [
            "return only", "nothing else", "no explanation",
            "result:", "edited:", "translation:", "corrected:",
            "rephrased:", "output:", "[output]",
        ];
        if meta.iter().any(|p| ll.starts_with(p) || ll == *p) {
            continue;
        }
        if !l.is_empty() {
            result_lines.push(line);
        }
    }

    let result = result_lines.join("\n").trim().to_string();
    if result.is_empty() {
        // Last resort: first non-empty line of original
        s.lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or(s)
            .trim()
            .to_string()
    } else {
        result
    }
}

fn strip_wrapping_quotes(s: &str) -> &str {
    let s = s.trim();
    if (s.starts_with('"') && s.ends_with('"'))
        || (s.starts_with('\'') && s.ends_with('\''))
        || (s.starts_with('\u{201C}') && s.ends_with('\u{201D}'))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

fn remove_markdown_bold(s: &str) -> String {
    // **text** → text
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '*' {
            if chars.peek() == Some(&'*') {
                chars.next(); // skip second *
            }
            // skip single * too (italic)
        } else {
            result.push(c);
        }
    }
    result
}
