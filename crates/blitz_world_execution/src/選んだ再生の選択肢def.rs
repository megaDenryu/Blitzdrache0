//! DLLの組み直しをまたいでも、番号のずれを起こさず選択肢を指す名前。

/// 再生の選択肢を指す所有する名前。現行のゲームにあるかは、ゲーム側が検索するときに確かめる。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 選んだ再生の選択肢 {
    名前: String,
}

impl blitz_design::M不変Data for 選んだ再生の選択肢 {}
impl blitz_design::MValueObject for 選んだ再生の選択肢 {}

impl 選んだ再生の選択肢 {
    /// 所有する名前から選択した値を作る。DLLの中の文字列は借りない。
    pub fn from名前(名前: String) -> Self {
        Self { 名前 }
    }

    /// 表示・保存・ゲーム側の検索に使う名前を貸す。
    pub fn 名前(&self) -> &str {
        &self.名前
    }
}
