//! @explain @coupled 大気のベイク済み画像標本ディスクリプタのバインド番号と型の対応を持つ。レイアウト・プールの容量・セットへの書き込みが
//! すべてこの1箇所の対応を読むため、番号と型の食い違いが起こらない。
//!
//! 注意: 番号は`shaders/sky_atmosphere_lookup.slang`の`vk::binding`のset1側と一致させる。
//! 注意: 2枚のベイク済み画像のレイアウトはGENERALである。レンダーグラフの画像用途「焼いた画像の画素段参照」が
//! 同じレイアウトへ切り替えており、ここの値とバリアの導出先が食い違うと検証層がレイアウト不一致を報告する。

use ash::vk;

use super::大気のベイク済み画像標本の束縛先;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号, 結ぶ現物};
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::大気のベイク済み画像の資源::ディスクリプタの共通;

const 宣言: 宣言した束縛List<3> = 宣言した束縛List::new([
    (束縛番号::new(0), vk::DescriptorType::UNIFORM_BUFFER, vk::ShaderStageFlags::FRAGMENT),
    (束縛番号::new(1), vk::DescriptorType::COMBINED_IMAGE_SAMPLER, vk::ShaderStageFlags::FRAGMENT),
    (束縛番号::new(2), vk::DescriptorType::COMBINED_IMAGE_SAMPLER, vk::ShaderStageFlags::FRAGMENT),
]);

pub(super) fn try_レイアウトを作る(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<3>, レンダラーError> {
    宣言.try_セットレイアウトを確保する(device)
}

pub(super) fn try_プールを作る(device: &ash::Device) -> Result<vk::DescriptorPool, レンダラーError> {
    let セット数 = ディスクリプタの共通::セット数();
    let プールサイズ一覧 = 宣言.プールの内訳(セット数);
    let create_info = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&プールサイズ一覧);
    // @safety 安全性: deviceは生成済みで有効。
    Ok(unsafe { device.create_descriptor_pool(&create_info, None)? })
}

pub(super) fn 書き込む(device: &ash::Device, セット: &宣言から割り当てたセット<3>, sampler: vk::Sampler, 束縛先: &大気のベイク済み画像標本の束縛先, 添字: フレームスロット添字) {
    セット.書き込み先(device).並びの位置ごとに結ぶ([
        結ぶ現物::バッファ全体(束縛先.シェーダー定数一覧[添字.配列添字()]),
        読み画像(sampler, 束縛先.透過率ビュー),
        読み画像(sampler, 束縛先.スカイビュービュー),
    ]);
}

fn 読み画像(sampler: vk::Sampler, ビュー: vk::ImageView) -> 結ぶ現物 {
    結ぶ現物::サンプラー付きの画像 {
        ビュー,
        サンプラー: sampler,
        レイアウト: vk::ImageLayout::GENERAL,
    }
}
