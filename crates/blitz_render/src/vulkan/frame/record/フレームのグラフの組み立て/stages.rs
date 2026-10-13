//! 高水準なフレームの処理位置をレンダーグラフの具体的なパスへ展開する。

#[path = "stages/depth_prepass_stage.rs"]
mod depth_prepass_stage;
#[path = "stages/クラスタ選別の工程.rs"]
mod クラスタ選別の工程;
#[path = "stages/シーンの工程.rs"]
mod シーンの工程;
#[path = "stages/大気のベイク済み画像の工程.rs"]
mod 大気のベイク済み画像の工程;
#[path = "stages/局所可視性の工程.rs"]
mod 局所可視性の工程;
#[path = "stages/影の工程.rs"]
mod 影の工程;
#[path = "stages/時間再構成の工程.rs"]
mod 時間再構成の工程;
#[path = "stages/点光源の影の工程.rs"]
mod 点光源の影の工程;
#[path = "stages/空の工程.rs"]
mod 空の工程;
#[path = "stages/粒子の工程.rs"]
mod 粒子の工程;
#[path = "stages/間接照明の工程.rs"]
mod 間接照明の工程;

pub(super) use シーンの工程::シーンを積む;
pub(super) use 大気のベイク済み画像の工程::{大気のベイク済み画像を積む, 大気のベイク済み画像読みハンドル, 空の処理位置の読み先, 空中遠近を積む};
pub(super) use 影の工程::影を積む;
pub(super) use 時間再構成の工程::時間再構成を積む;
pub(super) use 点光源の影の工程::点光源の影を積む;
pub(super) use 空の工程::{空を積む, 空パスがベイク済み画像を参照するか};
pub(super) use 粒子の工程::粒子を積む;
pub(super) use 間接照明の工程::{遠方環境の消費画像, 間接照明を積む};

use crate::vulkan::frame::record::{シーン描画パス, スキニング処理パス, 布のパス};
use crate::vulkan::frame::{スキニング描画入力, 布描画入力};
use crate::vulkan::graph;

pub(super) fn スキニングを積む<'a>(グラフ: &mut graph::グラフ<'a>, 入力: Option<&'a スキニング描画入力>) -> Option<graph::バッファハンドル> {
    入力.map(|入力| {
        let ハンドル = グラフ.バッファを登録する(入力.出力バッファ, graph::前フレーム頂点入力読み直後状態());
        グラフ.パスを積む(スキニング処理パス::スキニング処理パスを宣言する(ハンドル, 入力));
        ハンドル
    })
}

pub(super) fn 布を積む<'a>(グラフ: &mut graph::グラフ<'a>, 入力: Option<&'a 布描画入力>, スキン済み: Option<graph::バッファハンドル>) -> Option<シーン描画パス::布ドロー<'a>> {
    入力.map(|入力| {
        let ハンドル = 布のパス::登録する(グラフ, 入力);
        布のパス::積む(グラフ, 入力, &ハンドル, スキン済み);
        シーン描画パス::布ドロー {
            入力, 頂点ハンドル: ハンドル.布頂点
        }
    })
}
