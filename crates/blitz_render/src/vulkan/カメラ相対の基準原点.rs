//! @explain @purpose @coupled @see 描画1回ぶんのカメラ相対の基準原点と、それを頂点ステージへ渡すプッシュ定数境界。
//! シーン・シャドウ・布・粒子の4本の頂点シェーダーが同じ16バイトを読むため、値の形とVulkan側の範囲宣言をここ1箇所が持つ。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「適用点: チャンク由来の描画の基準原点」

use ash::vk;
use blitz_math::{カメラ相対位置, 大域ワールド位置, 大域ワールド位置の変換Error};

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

/// @purpose 16バイト境界へ揃えるため、xyzの3成分に余白1つを足した4成分で持つ。
const 成分数: usize = 4;
const バイト長: u32 = 16;

/// @explain 頂点のワールド位置へ加算するカメラ相対の基準原点位置。
#[derive(Clone, Copy)]
pub(crate) struct カメラ相対の基準原点 {
    成分: [f32; 成分数],
}

impl カメラ相対の基準原点 {
    pub(crate) fn from相対位置(位置: カメラ相対位置) -> Self {
        Self {
            成分: [位置.x().値(), 位置.y().値(), 位置.z().値(), 0.0],
        }
    }

    /// @purpose @explain 布と粒子の頂点位置は世界原点を基準にGPUで計算されるため、所有チャンクを持たない対象として世界原点を基準原点にする。
    pub(crate) fn try_from世界原点(カメラ大域原点: 大域ワールド位置) -> Result<Self, 大域ワールド位置の変換Error> {
        Ok(Self::from相対位置(大域ワールド位置::原点().try_toカメラ相対位置(カメラ大域原点)?))
    }

    pub(crate) fn バイト列(self) -> [u8; 16] {
        let mut バイト列 = [0u8; 16];
        for (添字, 成分) in self.成分.iter().enumerate() {
            let 先頭 = 添字 * 4;
            バイト列[先頭..先頭 + 4].copy_from_slice(&成分.to_le_bytes());
        }
        バイト列
    }

    /// @explain パイプラインレイアウト生成時に宣言する範囲。頂点ステージだけが読む。
    pub(crate) fn プッシュ定数範囲() -> vk::PushConstantRange {
        vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::VERTEX).offset(0).size(バイト長)
    }

    /// @contract 注意: 呼び出し元がコマンドを積んでいる途中であることと、layoutがこの範囲を宣言済みであることを保証する。
    pub(crate) unsafe fn プッシュ定数として積む(self, 積み先: GPU命令の積み先<'_>, layout: vk::PipelineLayout) {
        // @safety 安全性: 呼び出し元がコマンドを積んでいる途中と、layoutが頂点ステージの16バイト範囲を宣言済みであることを保証する。
        unsafe {
            積み先.論理デバイス().cmd_push_constants(積み先.コマンドバッファ(), layout, vk::ShaderStageFlags::VERTEX, 0, &self.バイト列());
        }
    }
}
