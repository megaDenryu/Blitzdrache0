//! 布シミュレーション用ディスクリプタ(判断54): b0=定数バッファ、b1〜b13=ストレージ13本の統一レイアウトと、
//! 定数バッファ・介入だけが異なる進行中フレーム2セット。束縛番号の正本はこのファイルの定数であり、
//! cloth_step.slang冒頭の表と各シェーダーの宣言を`cargo xtask conform`が突き合わせる。

use ash::vk;

use super::buffers::布バッファ;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};

pub(crate) const 定数の束縛番号: 束縛番号 = 束縛番号::new(0);
pub(crate) const 粒子の束縛番号: 束縛番号 = 束縛番号::new(1);
pub(crate) const 前位置の束縛番号: 束縛番号 = 束縛番号::new(2);
pub(crate) const 介入の束縛番号: 束縛番号 = 束縛番号::new(3);
pub(crate) const 拘束の引数の束縛番号: 束縛番号 = 束縛番号::new(4);
pub(crate) const セルカウントの束縛番号: 束縛番号 = 束縛番号::new(5);
pub(crate) const セル格納の束縛番号: 束縛番号 = 束縛番号::new(6);
pub(crate) const 布頂点の束縛番号: 束縛番号 = 束縛番号::new(7);
pub(crate) const スキン済み頂点の束縛番号: 束縛番号 = 束縛番号::new(8);
pub(crate) const 目標の更新対応の束縛番号: 束縛番号 = 束縛番号::new(9);
pub(crate) const ラグランジュ乗数の束縛番号: 束縛番号 = 束縛番号::new(10);
pub(crate) const 目標拘束の引数の束縛番号: 束縛番号 = 束縛番号::new(11);
pub(crate) const 目標位置の束縛番号: 束縛番号 = 束縛番号::new(12);
pub(crate) const 曲げ拘束の引数の束縛番号: 束縛番号 = 束縛番号::new(13);

pub(super) const 束縛の本数: usize = 14;
const 計算段: vk::ShaderStageFlags = vk::ShaderStageFlags::COMPUTE;
const ストレージバッファ: vk::DescriptorType = vk::DescriptorType::STORAGE_BUFFER;

/// 束縛の列。`write`が結ぶ現物の列はこの順である。
pub(super) const 束縛の宣言: 宣言した束縛List<束縛の本数> = 宣言した束縛List::new([
    (定数の束縛番号, vk::DescriptorType::UNIFORM_BUFFER, 計算段),
    (粒子の束縛番号, ストレージバッファ, 計算段),
    (前位置の束縛番号, ストレージバッファ, 計算段),
    (介入の束縛番号, ストレージバッファ, 計算段),
    (拘束の引数の束縛番号, ストレージバッファ, 計算段),
    (セルカウントの束縛番号, ストレージバッファ, 計算段),
    (セル格納の束縛番号, ストレージバッファ, 計算段),
    (布頂点の束縛番号, ストレージバッファ, 計算段),
    (スキン済み頂点の束縛番号, ストレージバッファ, 計算段),
    (目標の更新対応の束縛番号, ストレージバッファ, 計算段),
    (ラグランジュ乗数の束縛番号, ストレージバッファ, 計算段),
    (目標拘束の引数の束縛番号, ストレージバッファ, 計算段),
    (目標位置の束縛番号, ストレージバッファ, 計算段),
    (曲げ拘束の引数の束縛番号, ストレージバッファ, 計算段),
]);

pub(super) struct 布ディスクリプタ {
    レイアウト: 宣言から作ったセットレイアウト<束縛の本数>,
    プール: vk::DescriptorPool,
    セット一覧: [宣言から割り当てたセット<束縛の本数>; 進行中フレーム数],
}

impl 布ディスクリプタ {
    /// パイプラインレイアウトの宣言へ渡す境界。
    pub(super) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.レイアウト.レイアウトのハンドル()
    }

    /// パイプラインへの束縛へ渡す境界。
    pub(super) fn セットのハンドル(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.セット一覧[フレーム添字.配列添字()].セットのハンドル()
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: プールはこの構造体が唯一の所有者であり、その破棄がセットの解放を暗黙に行う。
        unsafe { device.destroy_descriptor_pool(self.プール, None) };
        self.レイアウト.破棄する(device);
    }
}

impl 布ディスクリプタ {
    pub(super) fn try_new(device: &ash::Device, バッファ: &布バッファ, スキン済み頂点バッファ: Option<vk::Buffer>) -> Result<Self, レンダラーError> {
        let レイアウト = 束縛の宣言.try_セットレイアウトを確保する(device)?;
        let セット数 = u32::try_from(進行中フレーム数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"));
        let 内訳 = 束縛の宣言.プールの内訳(セット数);
        let pool_info = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&内訳);
        // 安全性: deviceは生成済みで有効。失敗時はレイアウトを片付ける。
        let プール = match unsafe { device.create_descriptor_pool(&pool_info, None) } {
            Ok(プール) => プール,
            Err(エラー) => {
                レイアウト.破棄する(device);
                return Err(エラー.into());
            }
        };

        let セット一覧 = match レイアウト.try_進行中フレームスロットごとのセットを割り当てる(device, プール) {
            Ok(セット一覧) => セット一覧,
            Err(エラー) => {
                // 安全性: プールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(プール, None) };
                レイアウト.破棄する(device);
                return Err(エラー);
            }
        };

        let 一式 = Self { レイアウト, プール, セット一覧 };
        for フレーム添字 in フレームスロット添字::全スロット() {
            let セット = &一式.セット一覧[フレーム添字.配列添字()];
            super::write::布の束縛先をディスクリプタセットへ書き込む(device, セット, バッファ, スキン済み頂点バッファ, フレーム添字);
        }
        Ok(一式)
    }
}
