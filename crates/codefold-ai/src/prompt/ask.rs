use crate::model::request::AskAiRequest;
use crate::provider::client::AiPrompt;

pub fn build_ask_prompt(request: &AskAiRequest) -> AiPrompt {
    AiPrompt {
        system: ASK_SYSTEM_PROMPT.to_owned(),
        user: format!(
            "Question:\n{}\n\nPocket list:\n{}\n\nAI labels:\n{}\n\nFolded view:\n{}\n\nReturn JSON with shape {{\"relevant_pockets\":[1],\"confidence\":\"medium\",\"reason\":\"...\",\"suggested_commands\":[\"codefold {} --get 1\"]}}.",
            request.question,
            render_pocket_list(request),
            render_labels(request),
            request.folded_text,
            request.file
        ),
    }
}

fn render_pocket_list(request: &AskAiRequest) -> String {
    request
        .pockets
        .iter()
        .map(|pocket| {
            format!(
                "#{} lines={} chars={} range={}:{}",
                pocket.id,
                pocket.lines,
                pocket.chars,
                pocket.hidden_line_start,
                pocket.hidden_line_end
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_labels(request: &AskAiRequest) -> String {
    if request.labels.is_empty() {
        return "None. Do not imply hidden pocket code was inspected.".to_owned();
    }

    request
        .labels
        .iter()
        .map(|label| format!("#{}: {}", label.id, label.summary))
        .collect::<Vec<_>>()
        .join("\n")
}

const ASK_SYSTEM_PROMPT: &str = "You route code inspection.
You are not editing code.
You are not making final correctness claims.
Select relevant pocket IDs from the provided pocket list.
Use AI labels when provided.
Return the smallest useful set of pockets.
Return confidence, short reason, and suggested codefold --get command.
Return JSON only.";
