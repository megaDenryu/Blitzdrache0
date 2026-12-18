//! @explain @purpose コンピュートパイプラインの生成。布シミュレーション・大気のベイク済み画像・自動露出・クラスタ割り当て・局所可視性が使い、エントリ名と特殊化定数だけがパスごとに異なる。
//!
//! シェーダーモジュールの生成と同じ階層へ置くのは、生成に要る材料が論理デバイスとSPIR-Vのバイト列だけであり、
//! ここで作ったモジュールを呼び出し元へ渡さずその場で破棄できるためである。

use ash::vk;

use super::GPU資源の確保係;
use crate::error::レンダラーError;
use crate::vulkan::特殊化定数def::特殊化定数List;

impl GPU資源の確保係<'_> {
    pub(crate) fn try_コンピュートパイプラインを生成する(&self, layout: vk::PipelineLayout, spirv: &[u8], エントリ名: &std::ffi::CStr) -> Result<vk::Pipeline, レンダラーError> {
        self.try_特殊化定数付きのコンピュートパイプラインを生成する(layout, spirv, エントリ名, &特殊化定数List::default())
    }

    /// @explain `特殊化定数`をシェーダーの段へ与えてコンピュートパイプラインを作る。空の並びなら特殊化の情報を与えない。
    pub(crate) fn try_特殊化定数付きのコンピュートパイプラインを生成する(
        &self,
        layout: vk::PipelineLayout,
        spirv: &[u8],
        エントリ名: &std::ffi::CStr,
        特殊化定数: &特殊化定数List,
    ) -> Result<vk::Pipeline, レンダラーError> {
        let モジュール = self.try_シェーダーモジュールを生成する(spirv)?;
        let 特殊化情報 = 特殊化定数.to_vulkanの特殊化情報();
        let mut stage = vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::COMPUTE).module(モジュール).name(エントリ名);
        if let Some(情報) = &特殊化情報 {
            stage = stage.specialization_info(情報);
        }
        let create_info = vk::ComputePipelineCreateInfo::default().stage(stage).layout(layout);
        // @safety 安全性: stage・layout・特殊化情報は構築済み・生成済みの値のみを参照し、生成の呼び出しの間生きている。deviceは生成済みで有効。
        let 生成結果 = unsafe { self.device.create_compute_pipelines(vk::PipelineCache::null(), &[create_info], None) };
        // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
        unsafe { self.device.destroy_shader_module(モジュール, None) };
        match 生成結果 {
            Ok(一覧) => {
                let Some(&handle) = 一覧.first() else {
                    panic!("create_compute_pipelinesが成功したのにパイプラインが0本だった(Vulkan実装の契約違反)");
                };
                Ok(handle)
            }
            Err((_, エラー)) => Err(エラー.into()),
        }
    }
}
