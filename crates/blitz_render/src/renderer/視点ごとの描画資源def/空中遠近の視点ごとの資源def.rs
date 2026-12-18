//! @explain @purpose 1つの視点の空中遠近の組。その視点の空中遠近ボリュームと、そのボリュームとその視点の深度を結んだ合成のセットを持つ。
//!
//! 2つを1つの型に持つのは、合成のセットがボリュームのビューを結んでおり、片方だけがある状態に意味が無いためである。
//! ボリュームを焼くパイプラインは共有の大気のベイク済み画像の資源が、合成のパイプラインは共有の空の処理位置の資源が持つ。

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::大気のベイク済み画像の資源::{大気のベイク済み画像の資源, 空中遠近ボリューム, 空中遠近合成のセット};
use crate::vulkan::空の処理位置の資源::空中遠近合成資源;

pub(in crate::renderer) struct 空中遠近の視点ごとの資源 {
    ボリューム: 空中遠近ボリューム,
    合成のセット: 空中遠近合成のセット,
}

impl 空中遠近の視点ごとの資源 {
    /// @explain その視点のボリュームを確保し、そのボリュームを結んだ合成のセットを作る。
    pub(in crate::renderer) fn try_new(確保係: &GPU資源の確保係<'_>, 大気: &大気のベイク済み画像の資源, 合成: &空中遠近合成資源) -> Result<Self, レンダラーError> {
        let ボリューム = 大気.try_空中遠近ボリュームを作る(確保係)?;
        match 合成.try_視点ごとのセットを作る(確保係, &ボリューム.合成の束縛先()) {
            Ok(合成のセット) => Ok(Self { ボリューム, 合成のセット }),
            Err(エラー) => {
                ボリューム.破棄する(確保係.論理デバイス());
                Err(エラー)
            }
        }
    }

    pub(in crate::renderer) fn ボリュームmut(&mut self) -> &mut 空中遠近ボリューム {
        &mut self.ボリューム
    }

    pub(in crate::renderer) fn 合成のセット(&self) -> &空中遠近合成のセット {
        &self.合成のセット
    }

    /// @contract 注意: 合成のセットを、それが結ぶボリュームより先に破棄する。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        self.合成のセット.破棄する(device);
        self.ボリューム.破棄する(device);
    }
}
