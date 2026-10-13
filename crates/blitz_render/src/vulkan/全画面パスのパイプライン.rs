//! 全画面三角形で1枚の絵を描くパイプラインと、そのパイプラインだけが使うパイプラインレイアウトの組。
//! 頂点入力なし・ブレンドなし・動的ビューポート/シザーの固定機能を共有し、
//! 画素段エントリ名とプッシュ定数バイト数(0なら範囲なし)だけがパスごとに異なる(明るさの圧縮・光のにじみ・簡単な描き方の仕上げが共用)。
//! 簡単な描き方の背景の色だけは、セットを持たず、深度が一番遠い画素だけへ書く固定機能で組み立てる(`固定機能`の`全画面パスの深度`)。
//!
//! レイアウトを一緒に持つのは、この族ではパイプライン1本につきレイアウトが1つであり、寿命も所有者も同じだからである。
//! 族ごとに1つのレイアウトを共有する材質描画族は、この型を通らず`パイプライン台帳::layouts`が持つ。

#[path = "全画面パスのパイプライン/固定機能.rs"]
mod 固定機能;
#[path = "全画面パスのパイプライン/頂点と画素段のシェーダーモジュールdef.rs"]
mod 頂点と画素段のシェーダーモジュールdef;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー一式;
use 固定機能::全画面パスの深度;
use 頂点と画素段のシェーダーモジュールdef::頂点と画素段のシェーダーモジュール;

/// 前提: 全ポストプロセスシェーダーの頂点エントリはこの名前で統一する(tonemap.slang/bloom.slang)。
const 頂点エントリ名: &std::ffi::CStr = c"vertexMain";

pub(crate) struct 全画面パスのパイプライン {
    handle: vk::Pipeline,
    layout: vk::PipelineLayout,
}

impl 全画面パスのパイプライン {
    /// 深度を持たず、ディスクリプタセット1つと任意の即時定数を読む全画面パスのパイプラインを組み立てる。
    pub(crate) fn try_組み立てる(
        確保係: &GPU資源の確保係<'_>,
        カラー形式: vk::Format,
        ディスクリプタlayout: vk::DescriptorSetLayout,
        シェーダー: &シェーダー一式,
        画素段エントリ名: &std::ffi::CStr,
        プッシュ定数バイト数: u32,
    ) -> Result<Self, レンダラーError> {
        let モジュール = 頂点と画素段のシェーダーモジュール::try_fromシェーダー(確保係, シェーダー)?;
        let 結果 = Self::try_fromシェーダーモジュール(確保係.論理デバイス(), カラー形式, 全画面パスの深度::持たない, &[ディスクリプタlayout], &モジュール, 画素段エントリ名, プッシュ定数バイト数);
        モジュール.破棄する(確保係.論理デバイス());
        結果
    }

    /// 色の1枚と深度へ描き、深度が一番遠い値のままの画素だけへ書く全画面パスのパイプラインを組み立てる。ディスクリプタセットを持たず、画素段の即時定数だけを読む。
    pub(crate) fn try_from深度が一番遠い画素だけを塗るシェーダー(
        確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, シェーダー: &シェーダー一式, プッシュ定数バイト数: u32
    ) -> Result<Self, レンダラーError> {
        let モジュール = 頂点と画素段のシェーダーモジュール::try_fromシェーダー(確保係, シェーダー)?;
        let 結果 = Self::try_fromシェーダーモジュール(確保係.論理デバイス(), カラー形式, 全画面パスの深度::一番遠い画素だけへ書く, &[], &モジュール, c"fragmentMain", プッシュ定数バイト数);
        モジュール.破棄する(確保係.論理デバイス());
        結果
    }

    /// `create_graphics_pipelines`の生成結果から組を作り、失敗していたらレイアウトをその場で片付ける。ブレンドや深度の要否が違う全画面パス(空中遠近合成・時間再構成)も、失敗時の後始末は同じであるためこの口を通る。
    pub(crate) fn try_生成結果から取り出す(device: &ash::Device, layout: vk::PipelineLayout, 生成結果: Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>) -> Result<Self, レンダラーError> {
        match 生成結果 {
            Ok(一覧) => {
                let Some(&handle) = 一覧.first() else {
                    panic!("create_graphics_pipelinesが成功したのにパイプラインが0本だった(Vulkan実装の契約違反)");
                };
                Ok(Self { handle, layout })
            }
            Err((_, 誤り)) => {
                // 安全性: パイプライン生成に失敗したため、layoutを参照するパイプラインは存在しない。
                unsafe { device.destroy_pipeline_layout(layout, None) };
                Err(誤り.into())
            }
        }
    }

    pub(crate) const fn パイプラインのハンドル(&self) -> vk::Pipeline {
        self.handle
    }

    pub(crate) const fn パイプラインレイアウトのハンドル(&self) -> vk::PipelineLayout {
        self.layout
    }

    /// 前提: 破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: パイプラインとレイアウトはSelfが唯一の所有者である。
        unsafe {
            device.destroy_pipeline(self.handle, None);
            device.destroy_pipeline_layout(self.layout, None);
        }
    }
}
