//! @explain @contract @see ギズモの原点の計算: 動かす頂点の集まりと扱う形から、ギズモの原点(扱う形のメッシュにある動かす頂点の位置の平均)をワールドの位置で求める計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 集まりの値と、放したときのコマンドを作るメソッドは `動かす頂点の集まりdef.rs` が持ち、このファイルは、集まりと扱う形という入力から原点という答えを返す計算だけを持つ。
//! ワールドの位置へ写す規則は、層5の、扱う形のモデルの配置(`モデルの配置`)の1か所だけが持つ。

use std::collections::HashSet;

use blitz_design::MEntity;
use blitz_editor_view::{倍精度の位置, 倍精度の変位};
use blitz_math::ワールド;
use blitz_model_editing_core::頂点の識別子;
use blitz_model_editing_view::シーンビューで扱う形;

use super::動かす頂点の集まり;

impl 動かす頂点の集まり {
    /// @explain 形のメッシュにある動かす頂点の位置の平均を、ワールドの位置で求める。形のメッシュに動かす頂点が1つも無ければ無い。
    pub(in super::super) fn calc原点(&self, 形: &シーンビューで扱う形<'_>) -> Option<倍精度の位置<ワールド>> {
        let 動かす頂点set: HashSet<&頂点の識別子> = self.頂点list().iter().collect();
        let mut 基準: Option<倍精度の位置<ワールド>> = None;
        let mut 基準からの変位の合計 = 倍精度の変位::<ワールド>::from東と上と南(0.0, 0.0, 0.0);
        let mut 数: u32 = 0;
        let 配置 = 形.配置();
        for 頂点 in 形.メッシュ().頂点list().iter().filter(|頂点| 動かす頂点set.contains(頂点.識別子())) {
            let 位置 = 配置.to倍精度のワールド位置(頂点.位置());
            let 基準の位置 = *基準.get_or_insert(位置);
            基準からの変位の合計 = 基準からの変位の合計.足す(位置.引く(基準の位置));
            数 = 数.checked_add(1)?;
        }
        Some(基準?.変位を足す(基準からの変位の合計.倍にする(1.0 / f64::from(数))))
    }
}
