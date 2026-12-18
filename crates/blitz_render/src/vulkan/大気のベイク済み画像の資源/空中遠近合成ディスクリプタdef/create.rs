//! @explain @contract 空中遠近合成ディスクリプタの生成局面。共有のレイアウトは合成のパイプラインを組み立てる直前に1回、
//! 視点ごとのセット(2つのサンプラー・プール・セット)は視点ごとの描画資源を作るときに1回作り、ボリュームだけを束縛する。
//! 深度は毎フレームの束縛であり、ここでは結ばない。途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::{binding, 空中遠近合成のセット, 空中遠近合成の束縛先, 空中遠近合成ディスクリプタ};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::sync::フレームスロット添字;

impl 空中遠近合成ディスクリプタ {
    pub(crate) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        Ok(Self {
            layout: binding::try_レイアウトを作る(device)?,
        })
    }

    /// @explain 1つの視点の合成のセットを、このレイアウトから割り当ててボリュームを結ぶ。
    pub(crate) fn try_視点ごとのセットを作る(&self, 確保係: &GPU資源の確保係<'_>, 束縛先: &空中遠近合成の束縛先) -> Result<空中遠近合成のセット, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 深度サンプラー = 確保係.try_最近傍サンプラーを作る()?;
        let ボリュームサンプラー = match 確保係.try_線形サンプラーを作る() {
            Ok(sampler) => sampler,
            Err(エラー) => return Err(作ったサンプラーを片付けて返す(device, &[深度サンプラー], エラー)),
        };
        let サンプラー配列 = [深度サンプラー, ボリュームサンプラー];
        let pool = match binding::try_プールを作る(device) {
            Ok(pool) => pool,
            Err(エラー) => return Err(作ったサンプラーを片付けて返す(device, &サンプラー配列, エラー)),
        };
        let set一覧 = match self.layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                return Err(作ったサンプラーを片付けて返す(device, &サンプラー配列, エラー));
            }
        };
        for 添字 in フレームスロット添字::全スロット() {
            binding::ボリュームを書き込む(device, &set一覧[添字.配列添字()], ボリュームサンプラー, 束縛先);
        }
        Ok(空中遠近合成のセット {
            pool,
            深度サンプラー,
            ボリュームサンプラー,
            set一覧,
        })
    }
}

/// @explain そこまでに作ったサンプラーを生成の逆順で片付ける。渡す一覧は作った順である。
fn 作ったサンプラーを片付けて返す(device: &ash::Device, 一覧: &[vk::Sampler], エラー: レンダラーError) -> レンダラーError {
    for sampler in 一覧.iter().rev() {
        // @safety 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
        unsafe { device.destroy_sampler(*sampler, None) };
    }
    エラー
}
