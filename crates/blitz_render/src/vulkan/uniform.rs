//! フレームごとのシェーダー定数バッファ3本(ビュー定数・多段影定数・空パス定数)の所有者。
//! 3本を1つの型が持つのは、どれも寿命がフレーム×ビューであり、進行中フレームごとの多重化の規律が同じためである。
//! 3本はビューとパスのセット(set0)へまとまる(参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「束縛頻度による4セット」)。
//!
//! 書き込みタイミングは呼び出し元(renderer/uniform_write.rs)がフェンス待ち後に行う。
//! 空パス定数は空の処理位置を持つフレーム構成でだけ書き、持たない構成では1度も書かない。

#[path = "uniform/create.rs"]
mod create;
#[path = "uniform/バイト列の書き込み.rs"]
pub(crate) mod バイト列の書き込み;
#[path = "uniform/ビュー定数のバイト列.rs"]
pub(crate) mod ビュー定数のバイト列;
#[path = "uniform/ビュー定数内容def.rs"]
pub(crate) mod ビュー定数内容def;
#[path = "uniform/多段影定数のバイト列.rs"]
pub(crate) mod 多段影定数のバイト列;
#[path = "uniform/多段影定数内容def.rs"]
pub(crate) mod 多段影定数内容def;
#[path = "uniform/定数バッファdef.rs"]
mod 定数バッファdef;
#[path = "uniform/空パス定数のバイト列.rs"]
pub(crate) mod 空パス定数のバイト列;
#[path = "uniform/空パス定数の書込指示.rs"]
pub(crate) mod 空パス定数の書込指示;
#[path = "uniform/空パス定数内容def.rs"]
pub(crate) mod 空パス定数内容def;

#[cfg(test)]
#[path = "uniform/シェーダーの構造体tests.rs"]
mod シェーダーの構造体tests;
#[cfg(test)]
#[path = "uniform/シェーダー定数のレイアウトtests.rs"]
mod シェーダー定数のレイアウトtests;
#[cfg(test)]
#[path = "uniform/空パス定数の書込指示tests.rs"]
mod 空パス定数の書込指示tests;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::フレームスロット添字;
use 定数バッファdef::定数バッファ;

pub(crate) use ビュー定数内容def::ビュー定数内容;
pub(crate) use 多段影定数内容def::多段影定数内容;
pub(crate) use 空パス定数内容def::空パス定数内容;

pub(crate) struct フレームシェーダー定数 {
    ビュー: 定数バッファ,
    多段影: 定数バッファ,
    空パス: 定数バッファ,
}

impl フレームシェーダー定数 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        create::try_フレームシェーダー定数を生成する(確保係)
    }

    pub(crate) fn ビュー定数のバッファ(&self, フレーム添字: フレームスロット添字) -> vk::Buffer {
        self.ビュー.フレームスロットのバッファ(フレーム添字)
    }

    pub(crate) fn 多段影のバッファ(&self, フレーム添字: フレームスロット添字) -> vk::Buffer {
        self.多段影.フレームスロットのバッファ(フレーム添字)
    }

    pub(crate) fn 空パスのバッファ(&self, フレーム添字: フレームスロット添字) -> vk::Buffer {
        self.空パス.フレームスロットのバッファ(フレーム添字)
    }

    pub(crate) fn try_ビュー定数を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, 内容: &ビュー定数内容) -> Result<(), レンダラーError> {
        self.ビュー.try_書き込む(device, フレーム添字, &ビュー定数のバイト列::toバイト列(内容))
    }

    pub(crate) fn try_多段影の定数を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, 内容: &多段影定数内容) -> Result<(), レンダラーError> {
        self.多段影.try_書き込む(device, フレーム添字, &多段影定数のバイト列::toバイト列(内容))
    }

    pub(crate) fn try_空パスの定数を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, 内容: &空パス定数内容) -> Result<(), レンダラーError> {
        self.空パス.try_書き込む(device, フレーム添字, &空パス定数のバイト列::toバイト列(内容))
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.空パス.破棄する(device);
        self.多段影.破棄する(device);
        self.ビュー.破棄する(device);
    }
}
