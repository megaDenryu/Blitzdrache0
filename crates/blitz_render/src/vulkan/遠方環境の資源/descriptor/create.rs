//! @explain 遠方環境ディスクリプタの生成局面。サンプラー・レイアウト・プール・セットを順に作り、束縛先を書き込む。
//! 呼ばれるのは遠方環境一式の組み立て時の1回だけであり、以降のフレームはセットを参照するだけである。
//! 途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::{binding, 遠方環境の束縛先, 遠方環境ディスクリプタ};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::sync::フレームスロット添字;

impl 遠方環境ディスクリプタ {
    pub(in crate::vulkan::遠方環境の資源) fn try_new(確保係: &GPU資源の確保係<'_>, 束縛先: 遠方環境の束縛先<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let sampler = 確保係.try_線形サンプラーを作る()?;
        let layout = match binding::try_遠方環境ディスクリプタのセットレイアウトを作る(device) {
            Ok(layout) => layout,
            Err(エラー) => return Err(サンプラーを片付けて返す(device, sampler, エラー)),
        };
        let pool = match binding::try_遠方環境ディスクリプタのプールを作る(device) {
            Ok(pool) => pool,
            Err(エラー) => {
                layout.破棄する(device);
                return Err(サンプラーを片付けて返す(device, sampler, エラー));
            }
        };
        let set一覧 = match layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                layout.破棄する(device);
                return Err(サンプラーを片付けて返す(device, sampler, エラー));
            }
        };
        for 添字 in フレームスロット添字::全スロット() {
            binding::遠方環境の束縛先をディスクリプタセットへ書き込む(device, &set一覧[添字.配列添字()], sampler, &束縛先, 添字);
        }
        Ok(Self { layout, pool, sampler, set一覧 })
    }
}

fn サンプラーを片付けて返す(device: &ash::Device, sampler: vk::Sampler, エラー: レンダラーError) -> レンダラーError {
    // @safety 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
    unsafe { device.destroy_sampler(sampler, None) };
    エラー
}
