//! @explain @purpose @external 経路を刻む生成パスが束縛するディスクリプタ。binding0が大気媒体のシェーダー定数、binding1が読む側の透過率のベイク済み画像、
//! binding2が読む側の多重散乱のベイク済み画像、binding3が書き込み先である。
//!
//! スカイビュー生成と空中遠近生成が同じ型を使う。どちらも「2枚の表を補間で参照しながら経路を刻み、1枚へ書く」という
//! 同じ束縛の形を持つためである。書き込み先が平面か立体かでディスクリプタの型は変わらない
//! (Vulkanのストレージ画像のディスクリプタ種別は次元で分かれない)。
//!
//! 2枚のベイク済み画像をストレージ画像でなくサンプラー付きで読むのは、経路の標本点ごとに任意のUVを参照し、テクセルの間を
//! 補間する必要があるためである(CPU正本の2つの表も同じ双一次補間を行う)。観測点・太陽の向き・カメラの視錐台は
//! シェーダー定数でなく即時定数で渡すため、このディスクリプタには載らない。
//! レイアウトとセットを別の型に分けるのは、空中遠近のボリュームが視点ごとにあり、視点ごとの`経路生成のセット`を共有のレイアウトから割り当てるためである。
//! スカイビューの2枚は共有のレイアウトとセットを1組ずつ持つ`経路生成ディスクリプタ`を使う。
//! 生成の手順は`create`が担い、ここは保持と参照と破棄だけを持つ。

#[path = "march_descriptor/binding.rs"]
mod binding;
#[path = "march_descriptor/create.rs"]
mod create;

pub(super) use create::try_経路生成のレイアウトを作る;

use ash::vk;

use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};

pub(super) struct 経路生成ディスクリプタ {
    layout: 宣言から作ったセットレイアウト<4>,
    セット: 経路生成のセット,
}

/// @explain 1つの書き込み先を結んだ、進行中フレームスロットごとのセットと、それを割り当てたプールと、読む2枚のサンプラー。
pub(crate) struct 経路生成のセット {
    pool: vk::DescriptorPool,
    sampler: vk::Sampler,
    set一覧: [宣言から割り当てたセット<4>; 進行中フレーム数],
}

/// @purpose ディスクリプタが結ぶ束縛先。3枚の画像のビューを取り違えないよう名前で受け取る。
pub(crate) struct 経路生成の束縛先<'a> {
    pub(crate) シェーダー定数一覧: &'a [vk::Buffer; 進行中フレーム数],
    pub(crate) 透過率ビュー: vk::ImageView,
    pub(crate) 多重散乱ビュー: vk::ImageView,
    pub(crate) 書き込み先ビュー: vk::ImageView,
}

impl 経路生成ディスクリプタ {
    pub(super) fn set(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.セット.set(フレーム添字)
    }

    pub(super) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        self.セット.破棄する(device);
        self.layout.破棄する(device);
    }
}

impl 経路生成のセット {
    pub(crate) fn set(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.set一覧[フレーム添字.配列添字()].セットのハンドル()
    }

    /// @contract 注意: セットを割り当てたレイアウトより先に破棄する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: poolの破棄がsetの解放を暗黙に行う。sampler・poolはSelfが唯一の所有者であり、破棄時点でGPU側の使用が完了している。
        unsafe {
            device.destroy_descriptor_pool(self.pool, None);
            device.destroy_sampler(self.sampler, None);
        }
    }
}
