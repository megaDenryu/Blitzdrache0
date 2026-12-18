//! @explain @contract 大気のベイク済み画像のうち、生成パスが束縛する側の資源(4つのディスクリプタと空中遠近のレイアウトと5本のコンピュートパイプライン)の所有者。
//! 触れるのはこの10個だけであり、画像もメモリも持たない。空中遠近のボリュームとそのセットは視点ごとにあり、`空中遠近ボリュームdef`が持つ。生成の途中で失敗したらそれまでに作ったハンドルを逆順に片付ける。
//!
//! 注意: 破棄はパイプラインを先、ディスクリプタを後にする。パイプラインレイアウトがディスクリプタセットレイアウトを参照するためである。

#[path = "大気のベイク済み画像の束縛def/create.rs"]
mod create;

use ash::vk;

use super::march_descriptor::経路生成ディスクリプタ;
use super::多重散乱ディスクリプタ::多重散乱ディスクリプタ;
use super::{pipeline, 透過率ディスクリプタ};
use crate::vulkan::descriptor::宣言から作ったセットレイアウト;
use crate::vulkan::sync::フレームスロット添字;

pub(super) struct 大気のベイク済み画像の束縛 {
    透過率ディスクリプタ: 透過率ディスクリプタ::透過率ディスクリプタ,
    多重散乱ディスクリプタ: 多重散乱ディスクリプタ,
    スカイビューディスクリプタ: 経路生成ディスクリプタ,
    遠方環境用スカイビューディスクリプタ: 経路生成ディスクリプタ,
    pub(super) 空中遠近のレイアウト: 宣言から作ったセットレイアウト<4>, // 視点ごとの空中遠近のセットを割り当てる
    pub(super) 透過率パイプライン: pipeline::生成パイプライン,
    pub(super) 多重散乱パイプライン: pipeline::生成パイプライン,
    pub(super) スカイビューパイプライン: pipeline::生成パイプライン,
    pub(super) 遠方環境用スカイビューパイプライン: pipeline::生成パイプライン,
    pub(super) 空中遠近パイプライン: pipeline::生成パイプライン,
}

impl 大気のベイク済み画像の束縛 {
    pub(super) fn 透過率セット(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.透過率ディスクリプタ.set(フレーム添字)
    }

    pub(super) fn 多重散乱セット(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.多重散乱ディスクリプタ.set(フレーム添字)
    }

    pub(super) fn スカイビューセット(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.スカイビューディスクリプタ.set(フレーム添字)
    }

    pub(super) fn 遠方環境用スカイビューセット(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.遠方環境用スカイビューディスクリプタ.set(フレーム添字)
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        self.空中遠近パイプライン.破棄する(device);
        self.遠方環境用スカイビューパイプライン.破棄する(device);
        self.スカイビューパイプライン.破棄する(device);
        self.多重散乱パイプライン.破棄する(device);
        self.透過率パイプライン.破棄する(device);
        self.空中遠近のレイアウト.破棄する(device);
        self.遠方環境用スカイビューディスクリプタ.破棄する(device);
        self.スカイビューディスクリプタ.破棄する(device);
        self.多重散乱ディスクリプタ.破棄する(device);
        self.透過率ディスクリプタ.破棄する(device);
    }
}
