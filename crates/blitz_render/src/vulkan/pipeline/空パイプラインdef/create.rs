//! @explain @purpose 空パイプライン生成のモジュールライフサイクル管理: シェーダーモジュールの生成→固定機能組み立て→破棄。
//! 固定機能ステートの詳細は`assemble`に委ねる(`pipeline/create.rs`と同じ分け方)。

use ash::vk;

use super::空パイプライン;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

impl 空パイプライン {
    /// @contract @explain `カラー形式`はシーンと同じ色アタッチメント(ポスト処理があればHDR中間画像)の形式、
    /// `深度形式`はシーンが書いた深度をそのまま読むための形式である。
    /// `ディスクリプタlayout一覧`はset0から順に並べたレイアウトであり、set0はビューとパスのセット、
    /// set1は大気のベイク済み画像を参照するレイアウトである。
    pub(crate) fn try_new(
        確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, 深度形式: vk::Format, ディスクリプタlayout一覧: &[vk::DescriptorSetLayout], シェーダー: &シェーダー
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 頂点モジュール = 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード())?;
        let 画素段モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
            Ok(モジュール) => モジュール,
            Err(エラー) => {
                // @safety 安全性: 頂点モジュールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_shader_module(頂点モジュール, None) };
                return Err(エラー);
            }
        };

        let 結果 = Self::try_fromシェーダーモジュール(device, カラー形式, 深度形式, ディスクリプタlayout一覧, 頂点モジュール, 画素段モジュール);

        // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
        unsafe {
            device.destroy_shader_module(頂点モジュール, None);
            device.destroy_shader_module(画素段モジュール, None);
        }
        結果
    }
}
