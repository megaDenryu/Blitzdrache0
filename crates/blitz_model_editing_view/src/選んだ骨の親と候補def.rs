//! @explain @purpose @contract @see 選んだ骨の親と候補: パネルが選んでいる骨の、今の親と、親にできる骨の組。
//! モデルの骨格の欄の「親」の選択欄が、描画1回のあいだに、選択欄の今の値と項目を作るために読む。材料の組み立てが、ファイルのモデルの骨格から1回だけ作る(欄の木と描画材料は、モデルの骨格を読み直さない)。
//! 親にできる骨は、コアの `モデルの骨格::iter親にできる骨`(自分と自分の子孫を除く。骨の列の順)が答える。選んだ骨がファイルのモデルの骨格に無ければ、この値は作れない。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務2dの設計.md` の決め6。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{モデルの骨格, 骨の識別子};

use crate::選んだ骨def::選んだ骨;

/// @explain 選んだ骨の親と候補とは、パネルが選んでいる骨の今の親(根の骨なら None)と、その骨の親にできる骨(骨の列の順)の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 選んだ骨の親と候補 {
    今の親: Option<骨の識別子>,
    親にできる骨list: Vec<骨の識別子>,
}

impl M不変Data for 選んだ骨の親と候補 {}
impl MValueObject for 選んだ骨の親と候補 {}

impl 選んだ骨の親と候補 {
    /// @explain @contract パネルが選んでいる骨と、ファイルのモデルの骨格から作る。選んだ骨がファイルのモデルの骨格に無ければ None を返す。
    pub(crate) fn from選んだ骨とファイルのモデルの骨格(選んだ骨: 選んだ骨, ファイルのモデルの骨格: &モデルの骨格) -> Option<Self> {
        let 骨 = ファイルのモデルの骨格.find骨(選んだ骨.骨())?;
        Some(Self {
            今の親: 骨.親(),
            親にできる骨list: ファイルのモデルの骨格.iter親にできる骨(選んだ骨.骨()).collect(),
        })
    }

    /// @explain 選んだ骨の今の親。根の骨なら None を返す。
    pub(crate) fn 今の親(&self) -> Option<骨の識別子> {
        self.今の親
    }

    /// @explain @contract 選んだ骨の親にできる骨。骨の列の順であり、選んだ骨と、その子孫を含まない。
    pub(crate) fn 親にできる骨list(&self) -> &[骨の識別子] {
        &self.親にできる骨list
    }
}
