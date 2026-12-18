//! @explain @contract 透過率ディスクリプタの生成局面。レイアウト・プール・セットの割当と、束縛先を指す内容の書き込みを行う。
//! 呼ばれるのは大気のベイク済み画像一式の組み立て時の1回だけであり、以降のフレームはセットを参照するだけである。

use ash::vk;

use super::透過率ディスクリプタ;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号, 結ぶ現物};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};
use crate::vulkan::大気のベイク済み画像の資源::ディスクリプタの共通;

const 宣言: 宣言した束縛List<2> = 宣言した束縛List::new([
    (束縛番号::new(0), vk::DescriptorType::UNIFORM_BUFFER, vk::ShaderStageFlags::COMPUTE),
    (束縛番号::new(1), vk::DescriptorType::STORAGE_IMAGE, vk::ShaderStageFlags::COMPUTE),
]);

impl 透過率ディスクリプタ {
    pub(in crate::vulkan::大気のベイク済み画像の資源) fn try_new(device: &ash::Device, シェーダー定数一覧: [vk::Buffer; 進行中フレーム数], 書き込み先: vk::ImageView) -> Result<Self, レンダラーError> {
        let layout = try_レイアウトを作る(device)?;
        let pool = match try_プールを作る(device) {
            Ok(pool) => pool,
            Err(エラー) => {
                layout.破棄する(device);
                return Err(エラー);
            }
        };
        let set一覧 = match layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                layout.破棄する(device);
                return Err(エラー);
            }
        };
        for 添字 in フレームスロット添字::全スロット() {
            書き込む(device, &set一覧[添字.配列添字()], シェーダー定数一覧[添字.配列添字()], 書き込み先);
        }
        Ok(Self { layout, pool, set一覧 })
    }
}

fn try_レイアウトを作る(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<2>, レンダラーError> {
    宣言.try_セットレイアウトを確保する(device)
}

fn try_プールを作る(device: &ash::Device) -> Result<vk::DescriptorPool, レンダラーError> {
    let セット数 = ディスクリプタの共通::セット数();
    let プールサイズ一覧 = 宣言.プールの内訳(セット数);
    let create_info = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&プールサイズ一覧);
    // @safety 安全性: deviceは生成済みで有効。
    Ok(unsafe { device.create_descriptor_pool(&create_info, None)? })
}

/// @coupled 注意: ストレージ画像のレイアウトはGENERALである。レンダーグラフの画像用途「コンピュート書き」が同じレイアウトへ切り替えており、
/// ここの値とバリアの導出先が食い違うと検証層がレイアウト不一致を報告する。
fn 書き込む(device: &ash::Device, セット: &宣言から割り当てたセット<2>, シェーダー定数: vk::Buffer, 書き込み先: vk::ImageView) {
    セット.書き込み先(device).並びの位置ごとに結ぶ([
        結ぶ現物::バッファ全体(シェーダー定数),
        結ぶ現物::サンプラー無しの画像 {
            ビュー: 書き込み先,
            レイアウト: vk::ImageLayout::GENERAL,
        },
    ]);
}
