//! コマンド記録の局面: レンダーグラフを構築して実行するだけにする。バリア発行・
//! begin/end renderingはグラフ実行器に集約する（参照: `_doc/設計/レンダーグラフ.md`、
//! `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`判断27〜28）。グラフの
//! 組み立て自体は`フレームのグラフの組み立て`に委ねる。
//!
//! セッション型のうち「積む」局面だけをここが持つ。積み始めは`session`、閉じて送信し提示する局面は`送信と提示`にある。
//! 3Dのパスを積まずにUIだけを描くフレームのグラフは`uiだけのフレームのグラフ`が組んで積む。

#[path = "record/depth_prepass_pass.rs"]
mod depth_prepass_pass;
#[path = "record/uiだけのフレームのグラフ.rs"]
mod uiだけのフレームのグラフ;
#[path = "record/ui描画パス.rs"]
mod ui描画パス;
#[path = "record/クラスタ選別パス.rs"]
mod クラスタ選別パス;
#[path = "record/シーン描画パス.rs"]
mod シーン描画パス;
#[path = "record/スキニング処理パス.rs"]
mod スキニング処理パス;
#[path = "record/パスの名前.rs"]
pub(crate) mod パスの名前;
#[path = "record/フレームのグラフの組み立て.rs"]
mod フレームのグラフの組み立て;
#[path = "record/光のにじみの拡大パス.rs"]
mod 光のにじみの拡大パス;
#[path = "record/光のにじみの縮小パス.rs"]
mod 光のにじみの縮小パス;
#[path = "record/全画面の描画.rs"]
mod 全画面の描画;
#[path = "record/局所可視性のパス.rs"]
mod 局所可視性のパス;
#[path = "record/布のパス.rs"]
mod 布のパス;
#[path = "record/影の描画.rs"]
mod 影の描画;
#[path = "record/影の描画パス.rs"]
mod 影の描画パス;
#[path = "record/明るさの圧縮パス.rs"]
mod 明るさの圧縮パス;
#[path = "record/時間再構成パス.rs"]
mod 時間再構成パス;
#[path = "record/点光源の影の描画.rs"]
mod 点光源の影の描画;
#[path = "record/点光源の影パス.rs"]
pub(crate) mod 点光源の影パス;
#[path = "record/空パス.rs"]
mod 空パス;
#[path = "record/空中遠近合成パス.rs"]
mod 空中遠近合成パス;
#[path = "record/粒子描画パス.rs"]
mod 粒子描画パス;
#[path = "record/粒子更新パス.rs"]
mod 粒子更新パス;
#[path = "record/自動露出のパス.rs"]
mod 自動露出のパス;
#[path = "record/読み戻しパス.rs"]
mod 読み戻しパス;
#[path = "record/重ね描きのパス.rs"]
mod 重ね描きのパス;

pub(crate) use uiだけのフレームのグラフ::UIだけのフレームの記録の材料;
pub(crate) use 布のパス::一刻みのパス数 as 布シミュレーションの一刻みのパス数;

use super::session::フレームのGPU命令を積むコマンドバッファ;
use super::{UI描画入力, フレーム画像一式, 任意描画入力, 描画対象入力, 描画方式};
use crate::extent::{シーンを描く矩形, 提示の寸法};
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::graph;
use crate::vulkan::パス別gpu計測::パスのクエリの対応;
use crate::vulkan::大気のベイク済み画像の資源::空中遠近の描画入力;
use crate::クリアカラーdef::クリアカラー;
use crate::フレーム構成def::フレーム構成;
use フレームのグラフの組み立て::組んだフレームのグラフ;

/// 1フレームぶんの記録が読む材料の組。1つの組にするのは、どれもそのフレームのグラフの形を決める材料であり、
/// 別々に受け取ると記録の署名と、グラフを組む工程の署名の両方が同じ並びで長くなるためである。
/// `視点一覧`は描く順に並んだ空でない列であり、先頭の視点の材料が1フレームに1回のパス(スキン・布・粒子の更新・点光源の影・共有の大気の焼き上げ・遠方環境)の入力も運ぶ。
#[derive(Clone, Copy)]
pub(crate) struct フレームの記録の材料<'材料> {
    pub(crate) フレーム構成: &'材料 フレーム構成,
    pub(crate) 提示の寸法: 提示の寸法, // 提示画像の登録とUIのパスが読む寸法
    pub(crate) クリア色: クリアカラー,
    pub(crate) 視点一覧: &'材料 [視点の記録の材料<'材料>],
    pub(crate) ui: Option<&'材料 UI描画入力>,
    pub(crate) 描画方式: &'材料 描画方式, // 読み戻すフレームでは、先頭の視点の画像か提示画像を読み戻す
}

/// 1つの視点の記録が読む材料。画像一式の提示画像と点光源の影は全視点で同じ値である。
pub(crate) struct 視点の記録の材料<'材料> {
    pub(crate) 画像一式: フレーム画像一式<'材料>,
    pub(crate) シーンを描く矩形: シーンを描く矩形, // 中間画像をこの寸法へ合わせ終えた矩形
    pub(crate) 描画対象: 描画対象入力<'材料>,
    pub(crate) 任意入力: 任意描画入力<'材料>,
    pub(crate) 空中遠近: Option<&'材料 空中遠近の描画入力>, // 空中遠近を合成する構成の視点だけが持つ
}

/// 1フレームぶんの記録の実績。GPU計測のマッピングと、計器が数える大気のベイク済み画像生成パスの本数と、視点ごとの3Dのパスの本数を返す。
pub(crate) struct 記録の実績 {
    pub(crate) 計測マッピング: Vec<パスのクエリの対応>,
    pub(crate) 大気のベイク済み画像生成パス数: u32,
    pub(crate) 間接照明生成パス数: crate::遠方環境::間接照明生成パス数,
    pub(crate) パスの名前list: Option<graph::パスの名前List>, // パスの並びの記録を始めた実行だけが`Some`。記録しない実行は1要素も確保しない
    pub(crate) 視点ごとの3dのパスの数: Vec<u32>,              // 記録の材料の視点一覧と同じ順
}

impl フレームのGPU命令を積むコマンドバッファ<'_> {
    /// 組んだフレームのグラフのパス列を宣言順に積む。閉じるのは`try_記録を閉じて送信し提示する`である。
    pub(crate) fn フレームのgpu命令を積む(&self, 組んだグラフ: 組んだフレームのグラフ<'_>, パスの名前list: Option<graph::パスの名前List>) -> 記録の実績 {
        組んだグラフ.実行器で積む(graph::グラフ実行器::new(self.積み先(), self.計測のクエリプール()), パスの名前list)
    }
}
