//! ゲーム固有の進行を、報告の見出しと値へ変換した後の1行として所有する。

/// ゲームが終了時に報告する、見出しと値の組。
#[derive(Clone)]
pub struct ゲームの報告行 {
    見出し: String,
    値: String,
}

impl blitz_design::M不変Data for ゲームの報告行 {}

impl ゲームの報告行 {
    /// 見出しから、値が空の報告行を作る。
    pub fn from見出し(見出し: String) -> Self {
        Self { 見出し, 値: String::new() }
    }

    /// 表示する値を指定した報告行を返す。
    #[must_use]
    pub fn with値(self, 値: String) -> Self {
        Self { 値, ..self }
    }

    /// 行の見出し。
    pub fn 見出し(&self) -> &str {
        &self.見出し
    }

    /// 見出しの後ろへ表示する値。
    pub fn 値(&self) -> &str {
        &self.値
    }
}
