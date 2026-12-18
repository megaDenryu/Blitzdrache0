//! @explain @see @purpose @contract @coupled 面の角の動かし方: ドラッグのあいだ、動かす面の角の UV を仮に動かした平面図の図形を作る計算。受け取るのは押したときに決めた動かす面の角と移動量の借用(`UVの仮の移動`)であり、返すのは平面図の図形の列である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! 動かす面の角かの判定は、押したときに作った面の角ごとの真偽値の表を1回読むだけで済み、集合を検索しない。メッシュと UV の列は変えず、仮に動かした UV の列だけを描くたびに作り、積み重ねを計算し直さない。
//! 動かした位置が有限でない面の角は、元の位置のまま見せる(左ボタンを離したときにコアの確認で弾かれる)。

use super::super::uvの図形::calc面の図形list;
use super::super::uvの重なりの除去::{iter重なりを除いた位置, iter重なりを除いた線分};
use super::super::動かす面の角def::UVの仮の移動;
use super::映しているUVの層;
use blitz_model_editing_core::{UVの位置, 面の角のUV};
use sengen_egui::図形;

impl 映しているUVの層<'_> {
    /// @explain 動かす面の角の UV を移動量だけ仮に動かした平面図の図形。強調する点は、動かした面の角の仮の位置である。
    pub(in super::super) fn calc仮に動かした図形list(&self, 移動: UVの仮の移動<'_>) -> Vec<図形> {
        let 仮の角list: Vec<面の角のUV> = self
            .uvlist
            .iter()
            .enumerate()
            .map(|(添字, &uv)| match uv {
                面の角のUV::置いた(位置) if 移動.動かすか(添字) => 位置.try_with動かした(移動.移動量).map_or(uv, 面の角のUV::置いた),
                面の角のUV::置いた(_) | 面の角のUV::未設定 => uv,
            })
            .collect();
        let 仮の層 = 映しているUVの層::fromメッシュとuvlist(self.メッシュ, &仮の角list);
        let 数 = self.面の角の数();
        let 動かした位置 = 仮の角list.iter().enumerate().filter(|(添字, _)| 移動.動かすか(*添字)).filter_map(|(_, 角)| find置いた位置(角));
        calc面の図形list(
            iter重なりを除いた線分(仮の層.iter面の線分(), 数),
            iter重なりを除いた位置(仮の角list.iter().filter_map(find置いた位置), 数),
            iter重なりを除いた位置(動かした位置, 移動.動かす面の角の数()),
        )
    }
}

// @explain UV を置いた面の角の位置。未設定なら無い。
fn find置いた位置(角: &面の角のUV) -> Option<UVの位置> {
    match *角 {
        面の角のUV::置いた(位置) => Some(位置),
        面の角のUV::未設定 => None,
    }
}
