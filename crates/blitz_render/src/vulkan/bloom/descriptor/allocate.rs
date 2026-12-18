//! @explain @purpose 段数に応じたプールとセット群を取り出す局面。呼ばれるのはピラミッドを作り直すたびであり、
//! レイアウトを作る局面(レンダラー生成時の1度だけ)と呼び出し頻度が違う。
//!
//! 宣言ごとに割り当てを分けるのは、1回の割り当てが1つのレイアウトしか受けないためである。

use ash::vk;

use super::光のにじみセット群;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::宣言から作ったセットレイアウト;

impl 光のにじみセット群 {
    pub(in crate::vulkan::bloom) fn try_from段数(
        device: &ash::Device, 単一読みレイアウト: &宣言から作ったセットレイアウト<1>, 二読みレイアウト: &宣言から作ったセットレイアウト<2>, 段数: usize
    ) -> Result<Self, レンダラーError> {
        let 拡大段数 = 段数.saturating_sub(1);
        let セット数 = 1 + 拡大段数 * 2;
        let ディスクリプタ数 = 1 + 拡大段数 + 拡大段数 * 2;
        let pool_size = vk::DescriptorPoolSize::default().ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER).descriptor_count(to_u32(ディスクリプタ数));
        let pool_size一覧 = [pool_size];
        let pool_info = vk::DescriptorPoolCreateInfo::default().max_sets(to_u32(セット数)).pool_sizes(&pool_size一覧);
        // @safety 安全性: deviceは生成済みで有効。
        let pool = unsafe { device.create_descriptor_pool(&pool_info, None)? };

        match try_段ごとのセットを取り出す(device, pool, 単一読みレイアウト, 二読みレイアウト, 拡大段数) {
            Ok(群) => Ok(群),
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                Err(エラー)
            }
        }
    }
}

/// @explain 単一読みを前処理1つと縮小の段数ぶん、二読みを拡大の段数ぶん取り出す。
fn try_段ごとのセットを取り出す(
    device: &ash::Device,
    pool: vk::DescriptorPool,
    単一読みレイアウト: &宣言から作ったセットレイアウト<1>,
    二読みレイアウト: &宣言から作ったセットレイアウト<2>,
    拡大段数: usize,
) -> Result<光のにじみセット群, レンダラーError> {
    let mut 単一読み一覧 = 単一読みレイアウト.try_プールからセットを割り当てる(device, pool, 1 + 拡大段数)?;
    let 拡大セット一覧 = 二読みレイアウト.try_プールからセットを割り当てる(device, pool, 拡大段数)?;
    let 縮小セット一覧 = 単一読み一覧.split_off(1);
    let Some(前処理セット) = 単一読み一覧.into_iter().next() else {
        panic!("前処理のセットが1つも割り当てられなかった");
    };
    Ok(光のにじみセット群::束ねる(pool, 前処理セット, 縮小セット一覧, 拡大セット一覧))
}

fn to_u32(値: usize) -> u32 {
    u32::try_from(値).unwrap_or_else(|_| panic!("ディスクリプタ数がu32に収まらない: {値}"))
}
