//! @explain @purpose @contract 外部持ち込み画像・バッファをグラフへ登録する際の初期状態。用途写像(`usage::画像用途の写像`等)とは別に扱う: どちらも「取得直後・前フレーム直後で今何も起きていない」状態であり、パス内で実際に使われる用途(カラー出力・提示等)とは異なる固有の値だから。
//! 焼いた画像(大気のベイク済み画像・遠方環境とその派生表現)の初期状態だけは、焼き直す場合と参照するだけの場合で1つの不変条件の表裏になるため`焼いた画像の初期状態`が持つ。局所可視度の2枚は記憶画像としても読まれるため`局所可視度の初期状態`が別に持つ。
//! 材質テクスチャ表の画像はレイアウトを常駐の転送が決めるため`材質テクスチャの初期状態`が別に持つ。UIテクスチャの画像も同じ理由で`uiテクスチャの初期状態`が別に持つ。

#[path = "初期状態/uiテクスチャの初期状態.rs"]
mod uiテクスチャの初期状態;
#[path = "初期状態/局所可視度の初期状態.rs"]
mod 局所可視度の初期状態;
#[path = "初期状態/時間再構成の初期状態.rs"]
mod 時間再構成の初期状態;
#[path = "初期状態/材質テクスチャの初期状態.rs"]
mod 材質テクスチャの初期状態;
#[path = "初期状態/残しておく3dの絵の初期状態.rs"]
mod 残しておく3dの絵の初期状態;
#[path = "初期状態/焼いた画像の初期状態.rs"]
mod 焼いた画像の初期状態;

pub(crate) use uiテクスチャの初期状態::uiテクスチャを画素段で読んだ直後の状態;
pub(crate) use 局所可視度の初期状態::局所可視度の画像の前フレーム直後状態;
pub(crate) use 時間再構成の初期状態::{前フレーム今のフレームの色読み直後状態, 前フレーム動きベクトル書き込み直後状態, 履歴画像の前フレーム直後状態};
pub(crate) use 材質テクスチャの初期状態::材質テクスチャを画素段で読んだ直後の状態;
pub(crate) use 残しておく3dの絵の初期状態::{残しておく3dの絵の深度の前フレーム直後状態, 残しておく3dの絵の色の前フレーム直後状態};
pub(crate) use 焼いた画像の初期状態::{焼いた画像を参照するだけのときの初期状態, 焼いた画像を焼き直すときの初期状態};

use ash::vk;

use super::state::画像状態;
use super::usage::画像用途の写像::深度書き込み段;
use super::バッファ状態::バッファ状態;

/// @explain @external @contract スワップチェーンから取得した直後のカラー画像の状態。
///
/// 注意: srcStageMaskはTOP_OF_PIPEではなくCOLOR_ATTACHMENT_OUTPUTにする。取得セマフォの待機はCOLOR_ATTACHMENT_OUTPUT段で行うため、最初のバリアがそれより早い段だと待機のスコープ外になり、vkAcquireNextImageKHRの読み出しに対してWRITE_AFTER_READ検証エラーになる。
/// layoutはUNDEFINEDのままでよい（このエンジンは常に全面クリアするため前回内容を保持する必要がない）。
pub(crate) fn 取得直後の色画像状態() -> 画像状態 {
    画像状態::new(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT, vk::AccessFlags2::empty(), vk::ImageLayout::UNDEFINED)
}

/// @explain @contract 深度画像の、前フレーム書き込み直後を想定した状態。
///
/// 注意: 進行中フレーム2枚で単一の深度画像を共有するため、前フレームの深度書き込みとのWAWハザードを安全化するstage/accessを保つ。layoutはUNDEFINEDにして内容を保持しない(本フレームでCLEARし直すため)。
pub(crate) fn 前フレーム深度書き込み直後状態() -> 画像状態 {
    画像状態::new(深度書き込み段(), vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE, vk::ImageLayout::UNDEFINED)
}

/// @explain @contract シャドウマップの、前フレーム「画素段シェーダー読み」直後を想定した状態。
///
/// 注意: シャドウマップはグラフの外(レンダラー)で毎フレーム使い回す固定サイズの
/// 単一画像(判断35)。グラフ内で最後にこの画像を使うパスは常にシーン描画(判断35の
/// シャドウ読み)のため、次フレーム冒頭のシャドウパス(深度書き)との間のWARハザードを
/// この値で表現する。layoutはUNDEFINEDにして内容を保持しない(本フレームでCLEARし直すため)。
pub(crate) fn 前フレームシャドウマップ読み直後状態() -> 画像状態 {
    画像状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_SAMPLED_READ, vk::ImageLayout::UNDEFINED)
}

/// @explain @contract HDR中間画像の、前フレーム「明るさの圧縮パスの画素段読み」直後を想定した状態(判断38)。
///
/// 注意: HDR画像はグラフの外(レンダラー)で毎フレーム使い回す。グラフ内で最後に
/// この画像を使うパスは常に明るさの圧縮(画素段読み)のため、次フレーム冒頭の
/// シーン描画(カラー書き)との間のWARハザードをこの値で表現する。layoutはUNDEFINEDにして
/// 内容を保持しない(本フレームでCLEARし直すため)。
pub(crate) fn 前フレームhdr中間画像読み直後状態() -> 画像状態 {
    画像状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_SAMPLED_READ, vk::ImageLayout::UNDEFINED)
}

/// @explain @contract 粒子ストレージバッファの、前フレーム「頂点段シェーダー読み」直後を想定した状態。
///
/// 注意: 粒子バッファはグラフの外(レンダラー)で毎フレーム使い回す(1回だけ確保)。
/// グラフ内で最後にこのバッファを使うパスは常に粒子描画(頂点段シェーダー読み)のため、
/// 次フレーム冒頭の粒子更新(コンピュート書き)との間のWARハザードをこの値で表現する。
pub(crate) fn 前フレーム粒子読み直後状態() -> バッファ状態 {
    バッファ状態::new(vk::PipelineStageFlags2::VERTEX_SHADER, vk::AccessFlags2::SHADER_STORAGE_READ)
}

/// @explain @contract 布シミュの中間バッファ(粒子・前位置・空間グリッド)の、前フレーム「コンピュート読み」直後を想定した状態(判断54)。
/// グラフ内で最後にこれらを使うパスはコンピュート読み(頂点生成・分離・仕上げ)のため。
pub(crate) fn 前フレームコンピュート読み出し後状態() -> バッファ状態 {
    バッファ状態::new(vk::PipelineStageFlags2::COMPUTE_SHADER, vk::AccessFlags2::SHADER_STORAGE_READ)
}

/// @explain @contract @rejected 直前の送信のコンピュートパスが書いたまま、まだ何も同期していないバッファの状態。
/// 提示のフレームの外で1回だけ積む読み戻し(布の粒子と乗数)が、コンピュート書きから転送読みへのバリアを導かせるために使う。
/// 読み直後の状態で登録すると読み→読みとして省略され、直前の送信の書き込みが転送へ見えない。
pub(crate) fn 直前送信コンピュート書き込み後状態() -> バッファ状態 {
    バッファ状態::new(vk::PipelineStageFlags2::COMPUTE_SHADER, vk::AccessFlags2::SHADER_STORAGE_WRITE)
}

/// @explain @contract 自動露出の露出状態バッファの、前フレーム「明るさの圧縮の画素段ストレージ読み」直後を想定した状態。
/// 注意: グラフ内で最後にこのバッファを使うパスは常に明るさの圧縮(画素段の読み)のため、次フレームの
/// 導出と適応(コンピュート書き)との間のWARハザードをこの値で表現する。
pub(crate) fn 前フレーム画素段読み直後状態() -> バッファ状態 {
    バッファ状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_STORAGE_READ)
}

/// @explain @contract スキン済み頂点バッファの、前フレーム「頂点入力読み」直後を想定した状態(判断44)。
///
/// 注意: グラフ内で最後にこのバッファを使うパスは常にシーン描画(頂点入力読み)のため、
/// 次フレーム冒頭のスキニング(コンピュート書き)との間のWARハザードをこの値で表現する。
pub(crate) fn 前フレーム頂点入力読み出し後状態() -> バッファ状態 {
    バッファ状態::new(vk::PipelineStageFlags2::VERTEX_INPUT, vk::AccessFlags2::VERTEX_ATTRIBUTE_READ)
}
