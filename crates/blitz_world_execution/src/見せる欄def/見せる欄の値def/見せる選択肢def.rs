//! @explain 今の名前と、選べる名前の一覧。

use super::見せる選択肢の生成Error;

/// @explain @contract 今選んでいる名前と、選べる名前の一覧。今の名前は、選べる名前の一覧の中にある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 見せる選択肢 {
    今の名前: String,
    選べる名前list: Vec<String>,
}

impl blitz_design::M不変Data for 見せる選択肢 {}
impl blitz_design::MValueObject for 見せる選択肢 {}

impl 見せる選択肢 {
    /// @explain @contract 今の名前と選べる名前の一覧から作る。今の名前が一覧に無ければ断る。
    pub fn try_from今の名前と選べる名前list(今の名前: String, 選べる名前list: Vec<String>) -> Result<Self, 見せる選択肢の生成Error> {
        if !選べる名前list.contains(&今の名前) {
            return Err(見せる選択肢の生成Error::今の名前が選べる名前に無い { 今の名前 });
        }
        Ok(Self { 今の名前, 選べる名前list })
    }

    pub fn 今の名前(&self) -> &str {
        &self.今の名前
    }

    /// @explain 選べる名前を、ゲームが答えた順に貸す。
    pub fn 選べる名前list(&self) -> &[String] {
        &self.選べる名前list
    }
}
