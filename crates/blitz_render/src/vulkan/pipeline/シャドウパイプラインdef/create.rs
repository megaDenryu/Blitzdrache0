//! @explain シャドウパイプライン生成のモジュールライフサイクル管理: シェーダーモジュールの
//! 生成→固定機能組み立て→破棄を担う(グラフィックスパイプラインと同じ様式)。

use ash::vk;

use super::assemble;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(in crate::vulkan::pipeline) fn try_シャドウパイプラインを生成する(
    確保係: &GPU資源の確保係<'_>,
    深度形式: vk::Format,
    標本数: vk::SampleCountFlags,
    layout: vk::PipelineLayout,
    シェーダー: &シェーダー,
) -> Result<vk::Pipeline, レンダラーError> {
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

    let 結果 = assemble::try_シャドウの固定機能を組み立てる(device, 深度形式, 標本数, layout, 頂点モジュール, 画素段モジュール);

    // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
    unsafe {
        device.destroy_shader_module(頂点モジュール, None);
        device.destroy_shader_module(画素段モジュール, None);
    }
    結果
}
