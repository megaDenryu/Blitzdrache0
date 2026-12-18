//! @explain @coupled @contract 材質テクスチャ表の画像をグラフへ登録するときの初期状態。対象は、毎フレーム書き換える地表の層の重みの画像である。
//!
//! 材質テクスチャ表の画像は、常駐させるときの転送がSHADER_READ_ONLY_OPTIMALへ移してから休ませ、シーン描画の画素段が
//! ディスクリプタの索引で読む。グラフはその読みをパスの宣言から知らないため、書き換えるフレームだけ画像を登録し、
//! 前のフレームの画素段の読みとの間のWARハザードをこの状態で表す。

use ash::vk;

use crate::vulkan::graph::state::画像状態;

/// @explain @contract 前のフレームのシーン描画が画素段で読んだ直後の、材質テクスチャ表の画像の状態。
///
/// 注意: layoutをUNDEFINEDにしてはならない。重みの画像は書き換えないフレームも中身を保ち、
/// UNDEFINEDからの切り替えは中身を捨てることを許すためである。
pub(crate) fn 材質テクスチャを画素段で読んだ直後の状態() -> 画像状態 {
    画像状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_SAMPLED_READ, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
}
