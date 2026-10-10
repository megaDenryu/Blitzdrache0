//! 布シミュレーションのバッファ群(判断54)。粒子・前位置・拘束の引数・ラグランジュ乗数・空間グリッド2本・
//! 布頂点(STORAGE|VERTEX)・インデックス・目標拘束の引数・目標位置・目標の更新対応・曲げ拘束の引数と、進行中フレーム2重の介入キュー・定数UBO(ホスト可視)。
//! 静的な引数(拘束の引数・目標拘束の引数)と毎刻み書き換える状態(ラグランジュ乗数・目標位置)を同じバッファへ詰めない(判断9)。生成手順は`create`にある。

#[path = "buffers/create.rs"]
mod create;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{フレームスロットごとのバッファ, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::フレームスロット添字;

pub(super) struct 布バッファ {
    pub(super) 粒子: 専用メモリ付きバッファ,
    pub(super) 前位置: 専用メモリ付きバッファ,
    pub(super) 拘束の引数: 専用メモリ付きバッファ,
    pub(super) ラグランジュ乗数: 専用メモリ付きバッファ,
    pub(super) セルカウント: 専用メモリ付きバッファ,
    pub(super) セル格納: 専用メモリ付きバッファ,
    pub(super) 布頂点: 専用メモリ付きバッファ,
    pub(super) インデックス: 専用メモリ付きバッファ,
    pub(super) 目標拘束の引数: 専用メモリ付きバッファ,
    pub(super) 目標位置: 専用メモリ付きバッファ,
    pub(super) 目標の更新対応: 専用メモリ付きバッファ,
    pub(super) 曲げ拘束の引数: 専用メモリ付きバッファ,
    pub(super) 介入一覧: フレームスロットごとのバッファ,
    pub(super) 定数一覧: フレームスロットごとのバッファ,
}

impl 布バッファ {
    /// 前提: 呼び出しはフェンス待ち後(このスロットの前回GPU使用の完了後。判断24と同じ規律)。
    pub(super) fn try_介入を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, バイト列: &[u8]) -> Result<(), レンダラーError> {
        self.介入一覧.try_スロットの中身を書き換える(device, フレーム添字, バイト列)
    }

    /// 前提: 同上。
    pub(super) fn try_定数を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, バイト列: &[u8]) -> Result<(), レンダラーError> {
        self.定数一覧.try_スロットの中身を書き換える(device, フレーム添字, バイト列)
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        let 固定一覧 = [
            &self.粒子,
            &self.前位置,
            &self.拘束の引数,
            &self.ラグランジュ乗数,
            &self.セルカウント,
            &self.セル格納,
            &self.布頂点,
            &self.インデックス,
            &self.目標拘束の引数,
            &self.目標位置,
            &self.目標の更新対応,
            &self.曲げ拘束の引数,
        ];
        for バッファ in 固定一覧 {
            バッファ.破棄する(device);
        }
        self.介入一覧.破棄する(device);
        self.定数一覧.破棄する(device);
    }
}
