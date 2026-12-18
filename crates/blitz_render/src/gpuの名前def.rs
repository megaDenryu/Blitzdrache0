//! @explain @external @contract GPUの名前。物理デバイスの選定が選んだGPUの、ドライバが報告する名前(Vulkan の `VkPhysicalDeviceProperties::deviceName`)である。
//!
//! エディターの計測が、どのGPUで測ったかを報告へ書くために読む。物理デバイスの選定が候補の機材名を読むのも、この型の生成関数であり、名前を読む書き方を1か所に置く。
//! ドライバが終端の無い名前を報告したときは、空の文字列や作った名前で埋めず、読めなかったことを値に持つ。

use std::fmt;

use ash::vk;

/// @explain @external GPUの名前とは、物理デバイスの選定が選んだGPUについて、ドライバが報告する名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GPUの名前 {
    名前: Option<String>, // ドライバの報告を文字列として読めなかったときだけ`None`
}

impl GPUの名前 {
    pub(crate) fn from物理デバイスの性質(性質: &vk::PhysicalDeviceProperties) -> Self {
        Self {
            名前: 性質.device_name_as_c_str().ok().map(|名前| 名前.to_string_lossy().into_owned()),
        }
    }
}

impl fmt::Display for GPUの名前 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.名前 {
            Some(名前) => 書き先.write_str(名前),
            None => 書き先.write_str("(ドライバの報告からGPUの名前を読めなかった)"),
        }
    }
}
