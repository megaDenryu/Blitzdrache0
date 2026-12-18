//! @explain @purpose 二択の選択肢: 真偽や2つの値のどちらかを、2つの名前から選ぶ欄(層3の `欄の選択肢`)で見せ、選んだ名前から値へ戻す。
//! 層3の `欄の値` に真偽の欄が無いため、「つなぐ」「つながない」のように、人が意味の分かる2つの名前の選択肢で表す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{欄の値, 欄の選択肢};

use crate::欄の確定error::欄の確定Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 二択の選択肢 {
    項目: &'static str,
    真の名前: &'static str,
    偽の名前: &'static str,
}

impl M不変Data for 二択の選択肢 {}
impl MValueObject for 二択の選択肢 {}

impl 二択の選択肢 {
    /// @explain 項目の名前(失敗の文に使う)と、真の名前と、偽の名前から作る。
    pub(crate) const fn new(項目: &'static str, 真の名前: &'static str, 偽の名前: &'static str) -> Self {
        Self { 項目, 真の名前, 偽の名前 }
    }

    /// @explain @contract 今の値を選んだ状態の、2つの名前の選択肢の欄の値。真の名前が先に並ぶ。
    pub(crate) fn 欄の値(self, 真か: bool) -> 欄の値 {
        let 今の名前 = if 真か { self.真の名前 } else { self.偽の名前 };
        欄の値::選択肢(欄の選択肢::from今の名前と選べる名前list(今の名前.to_owned(), vec![self.真の名前.to_owned(), self.偽の名前.to_owned()]))
    }

    /// @explain @contract 選択肢の欄の値を、真か偽かへ戻す。選択肢の欄の値だけを受け付け、今の名前が2つの名前のどちらでもなければ断る。
    pub(crate) fn try_to真偽(self, 値: &欄の値) -> Result<bool, 欄の確定Error> {
        let Some(選択) = 値.as選択肢() else {
            return Err(欄の確定Error::値の種類が合わない { 期待する種類: "選択肢" });
        };
        match 選択.今の名前() {
            名前 if 名前 == self.真の名前 => Ok(true),
            名前 if 名前 == self.偽の名前 => Ok(false),
            名前 => Err(欄の確定Error::選んだ名前が選択肢に無い {
                項目: self.項目, 名前: 名前.to_owned()
            }),
        }
    }
}
