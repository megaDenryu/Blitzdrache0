//! 面の角の動かし方: UV のパネルで左ボタンを押したときに、選んだ面の角を動かすかと、動かす面の角の集合を決める計算と、ドラッグのあいだ動かす面の角の UV を仮に動かして見せる値を作る計算。受け取るのは押した点・選んだ面の角・拾う半径か、動かす面の角と移動量であり、返すのは動かす面の角の集合か、仮に動かした値である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! 動かす面の角は、選んだ面の角のうち、この UV の層の結果のメッシュにあり UV を置いた面の角だけに絞る。選んだ面の角の識別子は、下の層を変えて面の角が無くなっても、UV が未設定になっても、パネルに残るためであり、絞らずにコマンドを求めると、コアの確認が断る。

use std::borrow::Cow;
use std::collections::BTreeSet;

use blitz_model_editing_core::{UVの移動量, 面の角のUV, 面の角の識別子};
use sengen_egui::図の点;

use super::映しているUVの層;

impl 映しているUVの層<'_> {
    /// 押した点から拾う半径の中で一番近い、UV を置いた面の角が、選んだ面の角に入っていれば、動かす面の角の集合(選んだ面の角のうち、このメッシュにあり UV を置いた面の角)。一番近い面の角を選んでいないか、近い面の角が無ければ無い。拾う半径は UV の長さである。
    pub(crate) fn find押した点で動かす面の角set(&self, 点: 図の点, 選んだ面の角set: &BTreeSet<面の角の識別子>, 拾う半径: f64) -> Option<BTreeSet<面の角の識別子>> {
        let 押した面の角 = self.find近い面の角(点, 拾う半径)?;
        let 識別子list = self.calc面の角の識別子list();
        if !識別子list.get(押した面の角.添字()).is_some_and(|識別子| 選んだ面の角set.contains(識別子)) {
            return None;
        }
        let 動かす面の角set = self
            .iter_uvを置いた面の角()
            .filter_map(|(面の角, _, _)| 識別子list.get(面の角.添字()))
            .filter(|識別子| 選んだ面の角set.contains(*識別子))
            .cloned()
            .collect();
        Some(動かす面の角set)
    }

    /// 動かす面の角の UV を、移動量だけ仮に動かして見せる値。メッシュは変えない。ドラッグのあいだ平面図を仮の位置で描くために使い、積み重ねを計算し直さない。動かした位置が有限でない面の角は、元の位置のまま見せる(左ボタンを離したときにコアの確認が断る)。
    #[must_use]
    pub(crate) fn with仮に動かした(&self, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Self {
        let 識別子list = self.calc面の角の識別子list();
        let uvlist = self
            .uvlist
            .iter()
            .zip(&識別子list)
            .map(|(uv, 識別子)| match uv {
                面の角のUV::置いた(位置) if 面の角set.contains(識別子) => 位置.try_with動かした(移動量).map_or(*uv, 面の角のUV::置いた),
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
