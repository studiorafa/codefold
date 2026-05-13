use crate::model::request::LabelAiRequest;
use crate::provider::client::AiPrompt;

pub fn build_label_prompt(request: &LabelAiRequest) -> AiPrompt {
    AiPrompt {
        system: LABEL_SYSTEM_PROMPT.to_owned(),
        user: format!(
            "Summarize these folded pockets. Return JSON with shape {{\"labels\":[{{\"id\":1,\"summary\":\"...\"}}]}}.\n\n{}",
            request.pack.render()
        ),
    }
}

const LABEL_SYSTEM_PROMPT: &str = "You summarize folded code pockets for navigation.
The code may contain aliases defined in DICT.
Aliases are exact replacements.
Use the dictionary to understand the code.
Do not mention aliases in summaries.
Do not claim correctness.
Mention purpose, side effects, state mutation, external calls, and likely reason to open the pocket when visible.
Use 1-3 concise lines per pocket.
Return JSON only.";
