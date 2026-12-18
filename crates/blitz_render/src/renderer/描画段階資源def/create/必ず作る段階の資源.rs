//! @explain @purpose @contract フレーム構成と照明問い合わせ契約に依らず、どの起動でも作る段階の資源の生成局面。受け取るのは器の生成要求、返すのは4つの資源の組である。
//!
//! ここが持つのは4つの資源の生成順と、途中で失敗したときの巻き戻し順である。4つはどれもほかの資源を結ばず、順序に意味は無い。
//! 局所可視性と時間再構成のパイプラインは、視点ごとの中間画像が持つ画像とセットを読み書きするパスのパイプラインであり、全視点で共有するためここで1度だけ作る。

use super::描画段階資源の生成要求;
use crate::error::レンダラーError;
use crate::vulkan;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::クラスタ選別の資源::クラスタ選別の資源;
use crate::vulkan::局所可視性の資源def::局所可視性の映し方ごとのパイプライン;
use crate::vulkan::時間再構成の資源def::時間再構成の履歴の組ごとのパイプライン;

pub(super) struct 必ず作る段階の資源 {
    pub(super) クラスタ選別: クラスタ選別の資源,
    pub(super) 点光源の影: vulkan::pipeline::点光源の影のパイプライン,
    pub(super) 局所可視性: 局所可視性の映し方ごとのパイプライン,
    pub(super) 時間再構成: 時間再構成の履歴の組ごとのパイプライン,
}

impl 必ず作る段階の資源 {
    pub(super) fn try_from生成要求(要求: &描画段階資源の生成要求<'_>) -> Result<Self, レンダラーError> {
        let device = 要求.確保係.論理デバイス();
        let クラスタ選別 = クラスタ選別の資源::try_new(要求.確保係, &要求.シェーダー.クラスタ選別)?;
        let 点光源の影 = match vulkan::pipeline::点光源の影のパイプライン::try_new(要求.確保係, &要求.セットレイアウト.シャドウの並び(), &要求.シェーダー.点光源の影) {
            Ok(値) => 値,
            Err(エラー) => {
                クラスタ選別.破棄する(device);
                return Err(エラー);
            }
        };
        let 局所可視性 = match 局所可視性の映し方ごとのパイプライン::try_new(要求.確保係, &要求.シェーダー.局所可視性) {
            Ok(値) => 値,
            Err(エラー) => {
                点光源の影.破棄する(device);
                クラスタ選別.破棄する(device);
                return Err(エラー);
            }
        };
        match 時間再構成の履歴の組ごとのパイプライン::try_new(要求.確保係, &要求.シェーダー.時間再構成) {
            Ok(時間再構成) => Ok(Self {
                クラスタ選別,
                点光源の影,
                局所可視性,
                時間再構成,
            }),
            Err(エラー) => {
                局所可視性.破棄する(device);
                点光源の影.破棄する(device);
                クラスタ選別.破棄する(device);
                Err(エラー)
            }
        }
    }

    /// @explain 生成の逆順で片付ける。
    pub(super) fn 片付ける(&self, device: &GPUデバイス) {
        self.時間再構成.破棄する(device);
        self.局所可視性.破棄する(device);
        self.点光源の影.破棄する(device);
        self.クラスタ選別.破棄する(device);
    }
}
