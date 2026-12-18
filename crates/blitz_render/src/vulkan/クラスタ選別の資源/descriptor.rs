//! @explain @purpose 選別のコンピュートが読む生成側のセットのレイアウトと、1つの視点のスロットごとのセット。触れるのはレイアウト・プール・スロットごとのセットだけであり、
//! パイプラインも班の数も知らない。どの番号へ何を結ぶかは`binding`の束縛の宣言、プールの確保は`pool`が持つ。
//!
//! レイアウトは全視点で共有し、選別の資源が持つ。スロットごとのセットは視点ごとに持つ。結ぶバッファ(照明問い合わせ資源束の格子と光添字列)が視点ごと・スロットごとに別物だからである。

#[path = "descriptor/binding.rs"]
mod binding;
#[path = "descriptor/pool.rs"]
mod pool;

use ash::vk;

use self::binding::束縛の宣言;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 照明問い合わせのバッファ組, 結ぶ現物};

/// @contract @explain 呼び出しタイミング: レンダラー生成時の1回だけ。全視点のセットがこのレイアウトから割り当てられる。
pub(super) fn try_セットレイアウトを確保する(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<4>, レンダラーError> {
    束縛の宣言.try_セットレイアウトを確保する(device)
}

pub(super) struct クラスタ選別のディスクリプタ {
    pool: vk::DescriptorPool,
    スロットごとのセット: Vec<宣言から割り当てたセット<4>>,
}

impl クラスタ選別のディスクリプタ {
    /// @contract @explain 呼び出しタイミング: 視点ごとの描画資源を作るとき。以降のフレームはセットを束縛するだけである。
    pub(super) fn try_new(device: &ash::Device, レイアウト: &宣言から作ったセットレイアウト<4>, バッファ組一覧: &[照明問い合わせのバッファ組]) -> Result<Self, レンダラーError> {
        let pool = pool::try_生成する(device, バッファ組一覧.len())?;
        match レイアウト.try_プールからセットを割り当てる(device, pool, バッファ組一覧.len()) {
            Ok(スロットごとのセット) => {
                for (セット, バッファ組) in スロットごとのセット.iter().zip(バッファ組一覧) {
                    バッファ組を結ぶ(device, セット, *バッファ組);
                }
                Ok(Self { pool, スロットごとのセット })
            }
            Err(エラー) => {
                // @safety 安全性: プールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                Err(エラー)
            }
        }
    }

    /// @explain パイプラインへの束縛へ渡す境界。
    pub(super) fn スロットのセットのハンドル(&self, 添字: usize) -> vk::DescriptorSet {
        let Some(セット) = self.スロットごとのセット.get(添字) else {
            panic!("クラスタ選別のディスクリプタの範囲外のスロット{添字}が要求された");
        };
        セット.セットのハンドル()
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: プールはSelfが唯一の所有者であり、その破棄がセットの解放を暗黙に行う。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}

/// @contract 前提: 呼び出し時点でGPUがこのセットを使用していないこと(生成直後)。
fn バッファ組を結ぶ(device: &ash::Device, セット: &宣言から割り当てたセット<4>, バッファ組: 照明問い合わせのバッファ組) {
    セット.書き込み先(device).並びの位置ごとに結ぶ([
        結ぶ現物::バッファ全体(バッファ組.ヘッダ),
        結ぶ現物::バッファ全体(バッファ組.局所光列),
        結ぶ現物::バッファ全体(バッファ組.クラスタ格子),
        結ぶ現物::バッファ全体(バッファ組.クラスタ光添字列),
    ]);
}
