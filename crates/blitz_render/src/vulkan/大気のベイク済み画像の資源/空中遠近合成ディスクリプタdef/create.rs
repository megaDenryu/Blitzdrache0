//! 空中遠近合成ディスクリプタの生成局面。2つのサンプラー・レイアウト・プール・セットを順に作り、
//! ボリュームだけを束縛する。深度は毎フレームの束縛であり、ここでは結ばない。
//! 呼ばれるのは合成パイプラインを組み立てる直前の1回だけである。
//! 途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::{binding, 空中遠近合成の束縛先, 空中遠近合成ディスクリプタ};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::sync::フレームスロット添字;

impl 空中遠近合成ディスクリプタ {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 束縛先: &空中遠近合成の束縛先) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 深度サンプラー = 確保係.try_最近傍サンプラーを作る()?;
        let ボリュームサンプラー = match 確保係.try_線形サンプラーを作る() {
            Ok(sampler) => sampler,
            Err(誤り) => return Err(作ったサンプラーを片付けて返す(device, &[深度サンプラー], 誤り)),
        };
        let 二本 = [深度サンプラー, ボリュームサンプラー];
        let layout = match binding::try_レイアウトを作る(device) {
            Ok(layout) => layout,
            Err(誤り) => return Err(作ったサンプラーを片付けて返す(device, &二本, 誤り)),
        };
        let pool = match binding::try_プールを作る(device) {
            Ok(pool) => pool,
            Err(誤り) => {
                layout.破棄する(device);
                return Err(作ったサンプラーを片付けて返す(device, &二本, 誤り));
            }
        };
        let set一覧 = match layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(誤り) => {
                // 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                layout.破棄する(device);
                return Err(作ったサンプラーを片付けて返す(device, &二本, 誤り));
            }
        };
        for 添字 in フレームスロット添字::全スロット() {
            binding::ボリュームを書き込む(device, &set一覧[添字.配列添字()], ボリュームサンプラー, 束縛先);
        }
        Ok(Self {
            layout,
            pool,
            深度サンプラー,
            ボリュームサンプラー,
            set一覧,
        })
    }
}

/// そこまでに作ったサンプラーを生成の逆順で片付ける。渡す一覧は作った順である。
fn 作ったサンプラーを片付けて返す(device: &ash::Device, 一覧: &[vk::Sampler], 誤り: レンダラーError) -> レンダラーError {
    for sampler in 一覧.iter().rev() {
        // 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
        unsafe { device.destroy_sampler(*sampler, None) };
    }
    誤り
}
