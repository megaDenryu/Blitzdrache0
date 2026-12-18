//! @explain @rejected @purpose @see 空中遠近合成パスが束縛するディスクリプタ。binding0がシーンの深度、binding1が空中遠近ボリュームである。
//! 空パスの標本ディスクリプタと別に持つのは、束縛する資源が1枚も重ならないためである(合成はボリュームだけを参照し、
//! 空は透過率とスカイビューを参照する)。媒体のシェーダー定数を結ばないのは、合成が写像に惑星半径を要らず、
//! ボリュームの座標を画面の位置と距離だけから決めるためである。
//!
//! レイアウト(`空中遠近合成ディスクリプタ`)は合成のパイプラインと一緒に全視点で共有し、セット(`空中遠近合成のセット`)は視点ごとに持つ。
//! 結ぶ深度とボリュームが、どちらもその視点の資源だからである。
//! フレームスロットごとに1セットを持つのは、深度の束縛先を毎フレーム書き直すためである。深度画像は
//! 描き先の寸法の変更で作り直されるため、生成時に1度書いたビューは寸法変更で無効になる。1度書いて
//! 変更時だけ書き直す形を採らないのは、書き直しの契機を作り直しと結ぶ配線が要り、その配線の
//! 抜けが「破棄済みのビューを結んだセット」として現れるからである。書く量は画像1枚ぶんのディスクリプタであり、
//! 条件で分けるより不変条件を1つに保つ方を採る(大気媒体のシェーダー定数と同じ判断)。
//! 生成の手順は`create`、番号と型の対応は`binding`が担う。
//! 参照: `_doc/設計/空と日照と遠距離シャドウ.md`「空中遠近ボリュームの刻みと積分」

#[path = "空中遠近合成ディスクリプタdef/binding.rs"]
mod binding;
#[path = "空中遠近合成ディスクリプタdef/create.rs"]
mod create;

use ash::vk;

use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット};
use crate::vulkan::sync::{フレームスロット添字, 描画完了を待ち終えたスロット, 進行中フレーム数};

/// @explain 全視点で共有する合成のセットレイアウト。合成のパイプラインレイアウトがこのレイアウトを参照し、視点ごとのセットもここから割り当てる。
pub(crate) struct 空中遠近合成ディスクリプタ {
    layout: 宣言から作ったセットレイアウト<2>,
}

/// @explain 1つの視点の、進行中フレームスロットごとの合成のセットと、それを割り当てたプールと、2つのサンプラー。
pub(crate) struct 空中遠近合成のセット {
    pool: vk::DescriptorPool,
    深度サンプラー: vk::Sampler,
    ボリュームサンプラー: vk::Sampler,
    set一覧: [宣言から割り当てたセット<2>; 進行中フレーム数],
}

/// @purpose セットを作るときに結ぶ束縛先。深度はフレームごとに変わるためここに載せない。
pub(crate) struct 空中遠近合成の束縛先 {
    pub(crate) 空中遠近ビュー: vk::ImageView,
}

impl 空中遠近合成ディスクリプタ {
    pub(crate) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    /// @contract 注意: このレイアウトから割り当てた全視点のセットを先に破棄する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        self.layout.破棄する(device);
    }
}

impl 空中遠近合成のセット {
    pub(crate) fn set(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.set一覧[フレーム添字.配列添字()].セットのハンドル()
    }

    pub(crate) fn 深度を結び直す(&self, device: &ash::Device, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 深度ビュー: vk::ImageView) {
        binding::深度を書き込む(device, &self.set一覧[描画完了を待ち終えたスロット.添字().配列添字()], self.深度サンプラー, 深度ビュー);
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: poolの破棄がsetの解放を暗黙に行う。sampler・poolはSelfが唯一の所有者であり、破棄時点でGPU側の使用が完了している。
        unsafe {
            device.destroy_descriptor_pool(self.pool, None);
            device.destroy_sampler(self.ボリュームサンプラー, None);
            device.destroy_sampler(self.深度サンプラー, None);
        }
    }
}
