//! @explain @contract 経路生成ディスクリプタと経路生成のセットの生成局面。レイアウト・サンプラー・プール・セットを順に作り、束縛先を書き込む。
//! 共有のディスクリプタは大気のベイク済み画像一式の組み立て時に1回、視点ごとのセットは視点ごとの描画資源を作るときに1回作られる。
//! 途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::{binding, 経路生成のセット, 経路生成の束縛先, 経路生成ディスクリプタ};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::宣言から作ったセットレイアウト;
use crate::vulkan::sync::フレームスロット添字;

impl 経路生成ディスクリプタ {
    pub(in crate::vulkan::大気のベイク済み画像の資源) fn try_new(確保係: &GPU資源の確保係<'_>, 束縛先: 経路生成の束縛先<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let layout = try_経路生成のレイアウトを作る(device)?;
        match 経路生成のセット::try_new(確保係, &layout, 束縛先) {
            Ok(セット) => Ok(Self { layout, セット }),
            Err(エラー) => {
                layout.破棄する(device);
                Err(エラー)
            }
        }
    }
}

/// @explain 経路を刻む生成パスのセットレイアウト。視点ごとの空中遠近のセットは、共有のこのレイアウトから割り当てる。
pub(in crate::vulkan::大気のベイク済み画像の資源) fn try_経路生成のレイアウトを作る(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<4>, レンダラーError> {
    binding::try_レイアウトを作る(device)
}

impl 経路生成のセット {
    /// @explain `layout`から進行中フレームスロットごとのセットを割り当て、束縛先を書き込む。
    pub(in crate::vulkan::大気のベイク済み画像の資源) fn try_new(
        確保係: &GPU資源の確保係<'_>, layout: &宣言から作ったセットレイアウト<4>, 束縛先: 経路生成の束縛先<'_>
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let sampler = 確保係.try_線形サンプラーを作る()?;
        let pool = match binding::try_プールを作る(device) {
            Ok(pool) => pool,
            Err(エラー) => return Err(サンプラーを片付けて返す(device, sampler, エラー)),
        };
        let set一覧 = match layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                return Err(サンプラーを片付けて返す(device, sampler, エラー));
            }
        };
        for 添字 in フレームスロット添字::全スロット() {
            binding::書き込む(device, &set一覧[添字.配列添字()], sampler, &束縛先, 添字);
        }
        Ok(Self { pool, sampler, set一覧 })
    }
}

fn サンプラーを片付けて返す(device: &ash::Device, sampler: vk::Sampler, エラー: レンダラーError) -> レンダラーError {
    // @safety 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
    unsafe { device.destroy_sampler(sampler, None) };
    エラー
}
