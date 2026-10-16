//! 残しておく3Dの絵の色と深度の画像をグラフへ登録するときの初期状態。
//!
//! 2枚はフレームをまたいで中身を保つ。絵を持つ画像は、どのフレームでも最後に終端の用途を宣言して休むレイアウトへ戻すため、休むレイアウトで登録する。
//! 色は転送の読み取り元、深度は画素段の標本読み(重ね描きが読む)で休む。
//! 絵を持たない画像は、まだ1度も書かれていないか、書いたフレームが提示まで届いていない。レイアウトをUNDEFINEDにして中身を捨て、段とアクセスは書いたフレームが残しうる用途の和で表す。

use ash::vk;

use crate::vulkan::graph::state::画像状態;
use crate::vulkan::残しておく3dの絵def::残しておいた絵の有無;

/// 残しておく3Dの絵の色の画像の、前フレーム直後を想定した状態。
pub(crate) fn 残しておく3dの絵の色の前フレーム直後状態(有無: 残しておいた絵の有無) -> 画像状態 {
    match 有無 {
        残しておいた絵の有無::ある => 画像状態::new(vk::PipelineStageFlags2::COPY, vk::AccessFlags2::TRANSFER_READ, vk::ImageLayout::TRANSFER_SRC_OPTIMAL),
        残しておいた絵の有無::無い => 画像状態::new(vk::PipelineStageFlags2::COPY, vk::AccessFlags2::TRANSFER_READ | vk::AccessFlags2::TRANSFER_WRITE, vk::ImageLayout::UNDEFINED),
    }
}

/// 残しておく3Dの絵の深度の画像の、前フレーム直後を想定した状態。
pub(crate) fn 残しておく3dの絵の深度の前フレーム直後状態(有無: 残しておいた絵の有無) -> 画像状態 {
    match 有無 {
        残しておいた絵の有無::ある => 画像状態::new(vk::PipelineStageFlags2::FRAGMENT_SHADER, vk::AccessFlags2::SHADER_SAMPLED_READ, vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL),
        残しておいた絵の有無::無い => 画像状態::new(
            vk::PipelineStageFlags2::COPY | vk::PipelineStageFlags2::FRAGMENT_SHADER,
            vk::AccessFlags2::TRANSFER_WRITE | vk::AccessFlags2::SHADER_SAMPLED_READ,
            vk::ImageLayout::UNDEFINED,
        ),
    }
}
