//! 全画面パスのシェーダーの段とは、全画面パスのパイプラインの頂点段と画素段へ与える、2つのシェーダーモジュール・画素段の入口の名前・特殊化定数の組のことである。
//! 3つを1つの型にするのは、どれも段の作成情報(VkPipelineShaderStageCreateInfo)へ入る値であり、段の作成情報を組み立てる1か所だけが一緒に読むためである。
//! 特殊化定数は頂点段と画素段の両方へ与える。Vulkan はその段のモジュールが宣言していない番号を読み飛ばすため、番号をどちらの段が宣言しているかを呼び出し側が知らなくてよい。

use std::ffi::CStr;

use ash::vk;

use super::頂点と画素段のシェーダーモジュールdef::頂点と画素段のシェーダーモジュール;
use super::頂点エントリ名;
use crate::vulkan::特殊化定数def::特殊化定数List;

pub(super) struct 全画面パスのシェーダーの段<'a> {
    モジュール: &'a 頂点と画素段のシェーダーモジュール,
    画素段エントリ名: &'a CStr,
    特殊化定数: &'a 特殊化定数List,
}

impl<'a> 全画面パスのシェーダーの段<'a> {
    pub(super) const fn new(モジュール: &'a 頂点と画素段のシェーダーモジュール, 画素段エントリ名: &'a CStr, 特殊化定数: &'a 特殊化定数List) -> Self {
        Self {
            モジュール, 画素段エントリ名, 特殊化定数
        }
    }

    /// 段へ与える特殊化の情報。特殊化定数が空なら`None`である。呼び出し側は、段の作成情報がパイプラインの生成まで読むこの値を手元に置いてから`to_vulkanの段の並び`へ渡す。
    pub(super) fn to_vulkanの特殊化情報(&self) -> Option<vk::SpecializationInfo<'a>> {
        self.特殊化定数.to_vulkanの特殊化情報()
    }

    /// GPU境界: 頂点段と画素段の作成情報の並び。`特殊化情報`は`to_vulkanの特殊化情報`が返した値である。
    pub(super) fn to_vulkanの段の並び<'b>(&'b self, 特殊化情報: Option<&'b vk::SpecializationInfo<'b>>) -> [vk::PipelineShaderStageCreateInfo<'b>; 2] {
        let mut 頂点 = vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(self.モジュール.頂点()).name(頂点エントリ名);
        let mut 画素段 = vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(self.モジュール.画素段()).name(self.画素段エントリ名);
        if let Some(情報) = 特殊化情報 {
            頂点 = 頂点.specialization_info(情報);
            画素段 = 画素段.specialization_info(情報);
        }
        [頂点, 画素段]
    }
}
