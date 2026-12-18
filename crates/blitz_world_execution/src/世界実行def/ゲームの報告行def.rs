//! @explain ゲーム固有の進行を、報告の見出しと値へ変換した後の1行として所有する。

#[derive(Clone)]
pub struct ゲームの報告行 {
    見出し: String,
    値: String,
}

impl blitz_design::M不変Data for ゲームの報告行 {}

impl ゲームの報告行 {
    pub fn from見出し(見出し: String) -> Self {
        Self { 見出し, 値: String::new() }
    }

    #[must_use]
    pub fn with値(self, 値: String) -> Self {
        Self { 値, ..self }
    }

    pub fn 見出し(&self) -> &str {
        &self.見出し
    }

    pub fn 値(&self) -> &str {
        &self.値
    }
}
