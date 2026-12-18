//! @explain パイプライン生成のモジュールライフサイクル管理: シェーダーモジュールの生成→
//! 固定機能組み立て→破棄を担う。固定機能ステートの詳細は`グラフィックスパイプライン`に委ねる。

use ash::vk;

use super::グラフィックスパイプライン;
use super::色パスの描画先def::色パスの描画先;
use super::色パスの深度状態def::色パスの深度状態;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(super) fn try_グラフィックスパイプラインを生成する(
    確保係: &GPU資源の確保係<'_>,
    描画先: 色パスの描画先,
    layout: vk::PipelineLayout,
    シェーダー: &シェーダー,
    属性選択: グラフィックスパイプライン::頂点属性選択,
    深度状態: 色パスの深度状態,
) -> Result<vk::Pipeline, レンダラーError> {
    let device = 確保係.論理デバイス();
    let 頂点モジュール = 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード())?;
    let 画素段モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
        Ok(モジュール) => モジュール,
        Err(エラー) => {
            // @safety 安全性: 頂点モジュールはこのスコープだけが所有しており、以降は使用しない。
            unsafe { device.destroy_shader_module(頂点モジュール, None) };
            return Err(エラー);
        }
    };

    let 結果 = グラフィックスパイプライン::try_色パスの固定機能を組み立てる(device, 描画先, layout, 頂点モジュール, 画素段モジュール, 属性選択, 深度状態);

    // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
    unsafe {
        device.destroy_shader_module(頂点モジュール, None);
        device.destroy_shader_module(画素段モジュール, None);
    }
    結果
}
