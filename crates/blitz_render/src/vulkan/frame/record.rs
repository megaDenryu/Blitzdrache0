//! @explain @purpose @see 命令を積む局面: レンダーグラフを構築して実行するだけにする。バリア発行・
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
#[path = "record/ウインドウと視点の命令を積む材料def.rs"]
mod ウインドウと視点の命令を積む材料def;
#[path = "record/クラスタ選別パス.rs"]
mod クラスタ選別パス;
#[path = "record/シーン描画パス.rs"]
mod シーン描画パス;
#[path = "record/スキニング処理パス.rs"]
mod スキニング処理パス;
#[path = "record/パスの名前.rs"]
pub(crate) mod パスの名前;
#[path = "record/フレームのグラフの組み立て.rs"]
pub(crate) mod フレームのグラフの組み立て;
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
#[path = "record/描き方と映し方の組def.rs"]
pub(crate) mod 描き方と映し方の組def;
#[path = "record/提示画像と視点の深度def.rs"]
mod 提示画像と視点の深度def;
#[path = "record/提示画像の黒での消去パス.rs"]
mod 提示画像の黒での消去パス;
#[path = "record/明るさの圧縮パス.rs"]
mod 明るさの圧縮パス;
#[path = "record/時間再構成パス.rs"]
mod 時間再構成パス;
#[path = "record/残しておく3dの絵のパス.rs"]
mod 残しておく3dの絵のパス;
#[path = "record/点光源の影の描画.rs"]
mod 点光源の影の描画;
#[path = "record/点光源の影パス.rs"]
pub(crate) mod 点光源の影パス;
#[path = "record/空の描き方の材料def.rs"]
pub(crate) mod 空の描き方の材料def;
#[path = "record/空パス.rs"]
mod 空パス;
#[path = "record/空中遠近合成パス.rs"]
mod 空中遠近合成パス;
#[path = "record/簡単な描き方のパス.rs"]
mod 簡単な描き方のパス;
#[path = "record/簡単な描き方の視点の命令を積む材料def.rs"]
pub(crate) mod 簡単な描き方の視点の命令を積む材料def;
#[path = "record/簡単な陰影の共有セット束縛def.rs"]
pub(crate) mod 簡単な陰影の共有セット束縛def;
#[path = "record/粒子描画パス.rs"]
mod 粒子描画パス;
#[path = "record/粒子更新パス.rs"]
mod 粒子更新パス;
#[path = "record/自動露出のパス.rs"]
mod 自動露出のパス;
#[path = "record/読み戻しパス.rs"]
mod 読み戻しパス;
#[cfg(feature = "重ね描き")]
#[path = "record/重ね描きのパス.rs"]
mod 重ね描きのパス;

pub(crate) use uiだけのフレームのグラフ::UIだけのフレームの命令を積む材料;
pub(crate) use ウインドウと視点の命令を積む材料def::{ウインドウに置いた視点の命令を積む材料, ウインドウの命令を積む材料, 残しておいた絵の複写の材料, 視点の命令を積む材料};
pub(crate) use 布のパス::布の1刻みのパス数上限 as 布シミュレーションの1刻みのパス数;

use super::session::フレームのGPU命令を積むコマンドバッファ;
use super::フレームで共有するベイクの入力def::フレームで共有するベイクの入力;
use super::描画方式;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::graph;
use crate::vulkan::パス別gpu計測::積んだパスのクエリ;
use crate::vulkan::編集する画像::編集する画像の転送;
use crate::クリアカラーdef::クリアカラー;
use crate::フレーム構成def::フレーム構成;
use crate::要素が1つなら確保しないlist::要素が1つなら確保しないList;
use フレームのグラフの組み立て::組んだフレームのグラフ;

/// @explain @purpose @contract 1フレームぶんの命令を積む工程が読む材料の組。1つの組にするのは、どれもそのフレームのグラフの形を決める材料であり、
/// 別々に受け取ると命令を積む関数とグラフを組む工程の関数の両方で、同じ長い引数列を繰り返すことになるためである。
/// `ウインドウ一覧`は描く順に並んだ空でない列である。1フレームに1回のパス(スキン・布・粒子の更新・重みの画像の転送・点光源の影)の入力は、どの視点の材料が運んでもよく、グラフの持ち越しがそのフレームで1回だけ積む。
/// 共有の大気の焼き上げと遠方環境の入力は、視点の材料でなく`共有のベイク`から読む。完全な描き方の視点が無いフレームでも、焼き直しを求められればそのフレームで焼くためである。
/// 読み戻すフレームでは、`ウインドウ一覧`の先頭はメインのウインドウであり、その先頭の視点の画像か提示画像を読み戻す。
/// 編集する画像の転送は、視点に依らずフレームのグラフの先頭に1回だけ積む。書き換えの無いフレームは空である。
#[derive(Clone, Copy)]
pub(crate) struct フレームの命令を積む材料<'材料> {
    pub(crate) フレーム構成: &'材料 フレーム構成,
    pub(crate) クリア色: クリアカラー,
    pub(crate) ウインドウ一覧: &'材料 [ウインドウの命令を積む材料<'材料>],
    pub(crate) 描画方式: &'材料 描画方式,
    pub(crate) 共有のベイク: フレームで共有するベイクの入力<'材料>,
    pub(crate) 編集する画像の転送list: &'材料 [編集する画像の転送],
}

/// @explain 1フレームぶんの記録の実績。積んだパスのクエリと、計器が数える大気のベイク済み画像生成パスの本数と、視点ごとの3Dのパスの本数を返す。
pub(crate) struct 記録の実績 {
    pub(crate) 積んだパスのクエリ: 積んだパスのクエリ,
    pub(crate) 大気のベイク済み画像生成パス数: u32,
    pub(crate) 間接照明生成パス数: crate::遠方環境::間接照明生成パス数,
    pub(crate) 視点ごとの3dのパスの数: 要素が1つなら確保しないList<u32>, // 命令を積む材料のウインドウ一覧の順に、ウインドウごとの視点一覧の順で並べる
}

impl フレームのGPU命令を積むコマンドバッファ<'_> {
    /// @explain @contract 組んだフレームのグラフのパス列を宣言順に積む。閉じるのは`try_積み終えて送信し提示する`である。
    pub(crate) fn フレームのgpu命令を積む(&self, 組んだグラフ: 組んだフレームのグラフ<'_>) -> 記録の実績 {
        組んだグラフ.実行器で積む(graph::グラフ実行器::new(self.積み先(), self.パスのクエリの割り当て()))
    }
}
