//! @explain @purpose @contract 骨の木の行: モデルの骨格の欄の骨の木に並べる、骨1本分の行。骨の識別子と、親からの深さと、行に出す文字と、選んでいる骨かの組である。
//! 行に出す文字は「骨 <番号>」である。骨は名前を持たないため、骨の識別子の番号で呼ぶ。この文字を作るのはこの型の `from骨と深さと選ばれているか` の1か所だけである。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_model_editing_core::{モデルの骨格, 骨の識別子};

use crate::選んだ骨def::選んだ骨;

/// @explain 骨の木の行とは、モデルの骨格の欄の骨の木に出す骨1本分の、骨の識別子と、親からの深さ(根の骨は0)と、行に出す文字と、選んでいる骨かの組のことである。
pub(crate) struct 骨の木の行 {
    pub(crate) 骨: 骨の識別子,
    pub(crate) 深さ: usize,
    pub(crate) 表示: String,
    pub(crate) 選ばれているか: bool,
}

impl 骨の木の行 {
    /// @explain 骨と、親からの深さと、パネルが選んでいる骨かから、行を作る。選んでいる骨かは、選んでいる部分によらず、その骨を選んでいれば真である。
    pub(crate) fn from骨と深さと選ばれているか(骨: 骨の識別子, 深さ: usize, 選ばれているか: bool) -> Self {
        Self {
            骨,
            深さ,
            表示: format!("骨 {}", 骨.番号()),
            選ばれているか,
        }
    }
}

impl 骨の木の行 {
    /// @explain @purpose @coupled モデルの骨格の骨の列(深さ優先の行きがけ順。親が先)を、親の深さを添えた行の列にする。選んでいる骨の行は、選ばれているかが真になる。骨の木の欄とアニメーションのパネルの骨の行が、骨の呼び方と並べ方を2か所に作らず、同じ順と字下げと文字で並べるための1か所である。
    pub(crate) fn calc行list(モデルの骨格: &モデルの骨格, 選んだ骨: Option<選んだ骨>) -> Vec<Self> {
        let mut 骨ごとの深さ: HashMap<骨の識別子, usize> = HashMap::new();
        モデルの骨格
            .骨list()
            .iter()
            .map(|骨| {
                // @contract 骨の列は親が先に並ぶので、親の深さは先に求めてある。
                let 深さ = 骨.親().and_then(|親| 骨ごとの深さ.get(&親)).map_or(0, |親の深さ| 親の深さ + 1);
                骨ごとの深さ.insert(*骨.識別子(), 深さ);
                Self::from骨と深さと選ばれているか(*骨.識別子(), 深さ, 選んだ骨.is_some_and(|選択| 選択.骨() == *骨.識別子()))
            })
            .collect()
    }
}
