//! 面の角の動かし方: ドラッグのあいだ、動かす面の角の UV を仮に動かして見せる値を作る計算。受け取るのは動かす面の角の識別子の集合と移動量であり、返すのは、その面の角の UV を仮に動かした映しているUVの層である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! 動かす面の角の集合は、押したときに `拾えるUVの層` が、選んだ面の角のうち、この UV の層の結果のメッシュにあり UV を置いた面の角だけに絞ってある。

use std::borrow::Cow;
use std::collections::BTreeSet;

use blitz_model_editing_core::{UVの移動量, 面の角のUV, 面の角の識別子};

use super::映しているUVの層;

impl 映しているUVの層<'_> {
    /// 動かす面の角の UV を、移動量だけ仮に動かして見せる値。メッシュは変えない。ドラッグのあいだ平面図を仮の位置で描くために使い、積み重ねを計算し直さない。動かした位置が有限でない面の角は、元の位置のまま見せる(左ボタンを離したときにコアの確認で弾かれる)。
    #[must_use]
    pub(crate) fn with仮に動かした(&self, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Self {
        let 動かす番号set = self.メッシュ.to面の角の番号set(面の角set);
        let uvlist = self
            .メッシュ
            .iter面の角()
            .zip(self.uvlist.iter())
            .map(|((面の角, _, _), uv)| match uv {
                面の角のUV::置いた(位置) if 動かす番号set.contains(&面の角) => 位置.try_with動かした(移動量).map_or(*uv, 面の角のUV::置いた),
                面の角のUV::置いた(_) | 面の角のUV::未設定 => *uv,
            })
            .collect();
        Self {
            メッシュ: self.メッシュ,
            uvlist: Cow::Owned(uvlist),
            ファイル: self.ファイル,
        }
    }
}
