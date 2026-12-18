//! @explain @purpose @contract パイプラインキーから実物のVkPipelineを作る供給元。担当するのは、1つの描画族のシェーダーとレイアウトを借りて、
//! その族のキーだけをパイプラインへ変えることである。
//!
//! 族とシェーダーを1つの判別共用体で持つのは、シェーダーの取り違えを型で防ぐためである。族とシェーダーを別の欄に持つと、
//! シーンの族へシャドウのシェーダーを渡す組み合わせが呼び出し側の書き間違いだけで成立してしまう。
//! シェーダーを借りて持つのは、シェーダーの差し替えが「新しいシェーダーで作った供給元から新しい表を構築する」形になるためであり、
//! 供給元の寿命は1回の構築の間だけである。

#[path = "デバイスパイプライン供給元/family_dispatch.rs"]
mod family_dispatch;

use ash::vk;

use crate::error::{パイプライン台帳Error, レンダラーError};
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;
use crate::間接照明::材質変種別の画素段;

use super::key::パイプラインキー;
use super::layouts::材質描画族のレイアウト;
use super::supplier::パイプライン供給元;

/// @explain @purpose 材質を読む描画族と、その族が使うシェーダー。1つの供給元は1つの族だけを作る。
/// シーンと深度プリパスが同じ`材質変種別の画素段`を借りるのは、両者が同じ頂点段のSPIR-Vから作られるためである。
#[derive(Clone, Copy)]
pub(super) enum 材質描画族のシェーダー<'借用> {
    シーン(&'借用 材質変種別の画素段),
    シャドウ(&'借用 シェーダー),
    深度プリパス(&'借用 材質変種別の画素段),
}

impl 材質描画族のシェーダー<'_> {
    const fn 族の名前(self) -> &'static str {
        match self {
            Self::シーン(_) => "シーン",
            Self::シャドウ(_) => "シャドウ",
            Self::深度プリパス(_) => "深度プリパス",
        }
    }
}

pub(super) struct デバイスパイプライン供給元<'借用> {
    確保係: &'借用 GPU資源の確保係<'借用>,
    族: 材質描画族のシェーダー<'借用>,
    レイアウト: &'借用 材質描画族のレイアウト,
}

impl<'借用> デバイスパイプライン供給元<'借用> {
    pub(super) const fn new(確保係: &'借用 GPU資源の確保係<'借用>, 族: 材質描画族のシェーダー<'借用>, レイアウト: &'借用 材質描画族のレイアウト) -> Self {
        Self { 確保係, 族, レイアウト }
    }

    pub(super) const fn 確保係(&self) -> &'借用 GPU資源の確保係<'借用> {
        self.確保係
    }

    pub(super) const fn 族(&self) -> 材質描画族のシェーダー<'借用> {
        self.族
    }

    pub(super) const fn レイアウト(&self) -> &'借用 材質描画族のレイアウト {
        self.レイアウト
    }

    fn 族の不一致(&self, キー: パイプラインキー) -> レンダラーError {
        パイプライン台帳Error::族とキーの不一致 {
            族: self.族.族の名前(), 記述: キー.記述()
        }
        .into()
    }
}

impl パイプライン供給元 for デバイスパイプライン供給元<'_> {
    type 実体 = vk::Pipeline;

    fn try_パイプラインを生成する(&mut self, キー: パイプラインキー) -> Result<vk::Pipeline, レンダラーError> {
        self.try_族とキーからパイプラインを生成する(キー)
    }

    fn 破棄する(&mut self, 実体: vk::Pipeline) {
        パイプラインを破棄する(self.確保係.論理デバイス(), 実体);
    }
}

/// @explain @contract 台帳が所有するパイプライン1本の破棄。台帳の3つの表と供給元の差し替えがこの1つを共有する。
/// 前提: 呼び出し元がGPUの使用完了を保証してから呼ぶ。
pub(super) fn パイプラインを破棄する(device: &ash::Device, pipeline: vk::Pipeline) {
    // @safety 安全性: pipelineは台帳が唯一の所有者であり、破棄時点でGPU側の使用完了を呼び出し元が保証する。
    unsafe { device.destroy_pipeline(pipeline, None) };
}
