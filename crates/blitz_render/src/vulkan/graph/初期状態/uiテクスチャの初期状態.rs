//! @explain @contract UIテクスチャの画像をグラフへ登録するときの初期状態。対象は、部分の書き換えを写すフレームのUIテクスチャである。
//!
//! UIテクスチャは、登録の転送がSHADER_READ_ONLY_OPTIMALへ移してから休ませ、UIの描画パスの画素段がディスクリプタセットで読む。
//! 部分の書き換えを写すフレームだけ画像を登録し、前のフレームのUIの描画パスの読みとの間のWARハザードをこの状態で表す。

use ash::vk;

use crate::vulkan::graph::state::画像状態;

/// @explain @contract @external 前のフレームのUIの描画パスが画素段で読んだ直後の、UIテクスチャの画像の状態。
///
/// 注意: layoutをUNDEFINEDにしてはならない。部分の書き換えは画像の残りの画素を保たなければならず、UNDEFINEDからの切り替えは中身を捨てることを許すためである。
pub(crate) fn uiテクスチャを画素段で読んだ直後の状態() -> 画像状態 {
    画像状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_SAMPLED_READ, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
}
