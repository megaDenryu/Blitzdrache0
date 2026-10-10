//! 光のにじみ一式のパイプライン部(サンプラー・レイアウト2種・パイプライン3本)の生成。
//! ディスクリプタのプールとセットは空(null)のまま返し、`try_ディスクリプタを作り直す`が埋める。

use ash::vk;

use super::{descriptor, 光のにじみの資源};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::hdrターゲット::HDR形式;
use crate::vulkan::全画面パスのパイプライン::全画面パスのパイプライン;
use crate::シェーダーの組::シェーダー一式;

impl 光のにじみの資源 {
    /// パイプライン部だけを作り、ディスクリプタのセット群は空のまま返す。セット群は`try_ディスクリプタを作り直す`が埋める。
    pub(super) fn try_fromシェーダー(
        確保係: &GPU資源の確保係<'_>, 前処理シェーダー: &シェーダー一式, 縮小シェーダー: &シェーダー一式, 拡大シェーダー: &シェーダー一式
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let サンプラー = 確保係.try_線形サンプラーを作る()?;
        let (単一読みレイアウト, 二読みレイアウト) = match descriptor::try_レイアウト2種を作る(device) {
            Ok(組) => 組,
            Err(誤り) => {
                // 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_sampler(サンプラー, None) };
                return Err(誤り);
            }
        };

        // 描画先はすべてHDR形式のピラミッド画像(判断41)。プッシュ定数は使わない。
        let 仕様一覧: [(&シェーダー一式, &std::ffi::CStr, vk::DescriptorSetLayout); 3] = [
            (前処理シェーダー, c"prefilterMain", 単一読みレイアウト.レイアウトのハンドル()),
            (縮小シェーダー, c"downsampleMain", 単一読みレイアウト.レイアウトのハンドル()),
            (拡大シェーダー, c"upsampleMain", 二読みレイアウト.レイアウトのハンドル()),
        ];
        let mut 一覧: Vec<全画面パスのパイプライン> = Vec::new();
        for (シェーダー, エントリ名, レイアウト) in 仕様一覧 {
            match 全画面パスのパイプライン::try_組み立てる(確保係, HDR形式, レイアウト, シェーダー, エントリ名, 0) {
                Ok(パイプライン) => 一覧.push(パイプライン),
                Err(誤り) => {
                    for 生成済み in &一覧 {
                        生成済み.破棄する(device);
                    }
                    二読みレイアウト.破棄する(device);
                    単一読みレイアウト.破棄する(device);
                    // 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                    unsafe { device.destroy_sampler(サンプラー, None) };
                    return Err(誤り);
                }
            }
        }
        let [前処理, 縮小, 拡大] = 一覧.try_into().unwrap_or_else(|_| panic!("全画面パスのパイプラインが仕様の本数ぶん揃わなかった"));

        Ok(Self {
            前処理,
            縮小,
            拡大,
            サンプラー,
            単一読みレイアウト,
            二読みレイアウト,
            セット群: None,
        })
    }
}
