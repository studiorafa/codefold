#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiPackedPocket {
    pub id: usize,
    pub hidden_line_start: usize,
    pub hidden_line_end: usize,
    pub lines: usize,
    pub chars: usize,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiPack {
    pub pockets: Vec<AiPackedPocket>,
    pub warnings: Vec<String>,
}

impl AiPack {
    pub fn render(&self) -> String {
        self.pockets
            .iter()
            .map(|pocket| {
                format!(
                    "POCKET #{} lines={} chars={} range={}:{}\n{}",
                    pocket.id,
                    pocket.lines,
                    pocket.chars,
                    pocket.hidden_line_start,
                    pocket.hidden_line_end,
                    pocket.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}
