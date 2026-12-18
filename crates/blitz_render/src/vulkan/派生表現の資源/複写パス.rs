//! @purpose @see @explain 派生表現まわりのコピーのパス宣言を束ねるモジュール。画像から画像への複製は`最詳細段の複製`、
//! 画像からホスト可視バッファへのコピーは`読み戻しパス`、ホスト可視バッファから画像への書き込みは`書き込みパス`が持つ。
//!
//! 部分範囲の組み立てだけをここに置くのは、複製と読み戻しがどちらも同じ「段と層の指定」を要り、
//! 2箇所で書くと段や層数の取り違えが片方だけで起こるためである。

#[path = "複写パス/書き込みパス.rs"]
mod 書き込みパス;
#[path = "複写パス/最詳細段の複製.rs"]
mod 最詳細段の複製;
#[path = "複写パス/読み戻しパス.rs"]
mod 読み戻しパス;

use ash::vk;

pub(in crate::vulkan) use 書き込みパス::{全段の書き込みパスを作る, 最詳細段の書き込みパスを作る, 表の書き込みパスを作る};
pub(in crate::vulkan) use 最詳細段の複製::{最詳細段の複製のパス名, 最詳細段の複製パスを作る};
pub(in crate::vulkan) use 読み戻しパス::{立方体の読み戻しパスを作る, 表の読み戻しパスを作る};

/// @explain 立方体の派生画像の1テクセルのバイト数。4成分の半精度である。
pub(super) const 四成分テクセルのバイト数: u64 = 8;

/// @explain 反射率積分表の1テクセルのバイト数。2成分の半精度である。
pub(in crate::vulkan) const 二成分テクセルのバイト数: u64 = 4;

pub(super) fn 層の部分範囲(段: u32, 層数: u32) -> vk::ImageSubresourceLayers {
    vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(段).base_array_layer(0).layer_count(層数)
}
