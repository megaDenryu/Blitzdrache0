//! @explain 光のにじみの視点ごとの資源のうち、寸法に依らない部分(サンプラー・セットのレイアウト2種)の生成。
//! ディスクリプタのプールとセットは空のまま返し、`try_ディスクリプタを作り直す`が埋める。

use super::{descriptor, 光のにじみの資源};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;

impl 光のにじみの資源 {
    /// @explain サンプラーとセットのレイアウトだけを作り、ディスクリプタのセット群は空のまま返す。セット群は`try_ディスクリプタを作り直す`が埋める。
    pub(super) fn try_サンプラーとレイアウトから作る(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let サンプラー = 確保係.try_線形サンプラーを作る()?;
        match descriptor::try_レイアウト2種を作る(device) {
            Ok((単一読みレイアウト, 二読みレイアウト)) => Ok(Self {
                サンプラー,
                単一読みレイアウト,
                二読みレイアウト,
                セット群: None,
            }),
            Err(エラー) => {
                // @safety 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_sampler(サンプラー, None) };
                Err(エラー)
            }
        }
    }
}
