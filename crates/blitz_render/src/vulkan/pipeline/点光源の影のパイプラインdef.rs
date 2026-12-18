//! @purpose @explain @see 点光源の影の命令を積むパイプライン(判断n): 深度のみのグラフィックスパイプライン。頂点シェーダーが位置を
//! その面のライトビュー射影で変換し、画素段は空である。自分のパイプラインレイアウトを抱えたまま持ち回る。
//!
//! 多段影のパイプラインと別に持つのは3つの理由による。プッシュ定数が80バイト(基準原点+面の行列)であり
//! 20バイトの多段影と互換でないこと。ラスタライザの深度の偏りを持たず、偏りを標本する側の世界の長さで掛けること
//! (参照: `crates/blitz_render/src/点光源の影/深度の偏り.rs`)。頂点段が可視ID列を参照しないことである。
//!
//! 材質を1つも読まないため材質描画族の台帳の外に置く。台帳は材質変種を軸に持つ表であり、
//! 変種を1つも持たないパイプラインをそこへ入れると、材質の軸を読まないパイプラインへ材質の軸が強制される。

#[path = "点光源の影のパイプラインdef/assemble.rs"]
mod assemble;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::点光源の影の描画定数::点光源の影の描画定数;
use crate::vulkan::点光源の影の立方体配列::点光源の影の形式;
use crate::シェーダーの組::シェーダー;

use super::パイプラインレイアウト;

pub(crate) struct 点光源の影のパイプライン {
    pub(crate) handle: vk::Pipeline,
    layout: パイプラインレイアウト,
}

impl 点光源の影のパイプライン {
    /// @contract @explain `ディスクリプタlayout一覧`はset0から順にビューとパス・ジオメトリの2つである。頂点段が読むのは
    /// ジオメトリのセットの個体変換だけであるが、セット番号を1に固定するためset0も宣言する。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, ディスクリプタlayout一覧: &[vk::DescriptorSetLayout], シェーダー: &シェーダー) -> Result<Self, レンダラーError> {
        let layout = パイプラインレイアウト::try_確保する(確保係, ディスクリプタlayout一覧, 点光源の影の描画定数::プッシュ定数範囲())?;
        match try_点光源の影のパイプラインを生成する(確保係, layout.レイアウトのハンドル(), シェーダー) {
            Ok(handle) => Ok(Self { handle, layout }),
            Err(エラー) => {
                layout.破棄する(確保係.論理デバイス());
                Err(エラー)
            }
        }
    }

    pub(crate) const fn パイプラインレイアウトのハンドル(&self) -> vk::PipelineLayout {
        self.layout.レイアウトのハンドル()
    }

    /// @contract @coupled 前提: レンダラー全体の破棄順を持つ`renderer/レンダラーdef.rs`が、GPU待機の済んだ1段として呼ぶ。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: handleはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe { device.destroy_pipeline(self.handle, None) };
        self.layout.破棄する(device);
    }
}

/// @explain シェーダーモジュールの生成から破棄までの局面。パイプラインの生成呼び出しの間だけモジュールが要る。
fn try_点光源の影のパイプラインを生成する(確保係: &GPU資源の確保係<'_>, layout: vk::PipelineLayout, シェーダー: &シェーダー) -> Result<vk::Pipeline, レンダラーError> {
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
    let 結果 = assemble::try_点光源の影の固定機能を組み立てる(device, 点光源の影の形式, super::描画の標本数, layout, 頂点モジュール, 画素段モジュール);
    // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
    unsafe {
        device.destroy_shader_module(頂点モジュール, None);
        device.destroy_shader_module(画素段モジュール, None);
    }
    結果
}
