//! シャドウパイプライン(判断35): 深度のみのグラフィックスパイプライン。
//! 頂点シェーダーが位置をライトビュー射影変換し、画素段シェーダーは空。
//! 束縛するのはビューとパスのセット(多段影定数)とジオメトリのセット(個体レコード・可視ID列)の2つだけであり、
//! 材質のセットも照明問い合わせのセットも持たない(参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「束縛頻度による4セット」)。

#[path = "シャドウパイプラインdef/assemble.rs"]
mod assemble;
#[path = "シャドウパイプラインdef/create.rs"]
mod create;
#[path = "シャドウパイプラインdef/finish.rs"]
pub(in crate::vulkan::pipeline) mod finish;
#[path = "シャドウパイプラインdef/頂点入力.rs"]
pub(in crate::vulkan::pipeline) mod 頂点入力;

use ash::vk;

use crate::error::レンダラーError;
use crate::シェーダーの組::シェーダー一式;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::シャドウマップ::シャドウマップ形式;
use crate::vulkan::シャドウ描画定数::シャドウ描画定数;

use super::パイプラインレイアウト;

pub(super) use create::try_シャドウパイプラインを生成する;

pub(crate) struct シャドウパイプライン {
    pub(crate) handle: vk::Pipeline,
    layout: パイプラインレイアウト,
}

impl シャドウパイプライン {
    /// 自分のパイプラインレイアウトを抱えたまま持ち回る布のシャドウ経路だけが使う。
    /// 材質描画族のシャドウはレイアウトを台帳が族ごとに1つ持つため、この入口を通らない。
    /// `ディスクリプタlayout一覧` はset0から順に並べたビューとパス・ジオメトリの2つである。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, ディスクリプタlayout一覧: &[vk::DescriptorSetLayout], シェーダー: &シェーダー一式) -> Result<Self, レンダラーError> {
        let layout = パイプラインレイアウト::try_確保する(確保係, ディスクリプタlayout一覧, シャドウ描画定数::プッシュ定数範囲())?;
        match create::try_シャドウパイプラインを生成する(確保係, シャドウマップ形式, super::描画の標本数, layout.レイアウトのハンドル(), シェーダー) {
            Ok(handle) => Ok(Self { handle, layout }),
            Err(誤り) => {
                layout.破棄する(確保係.論理デバイス());
                Err(誤り)
            }
        }
    }

    /// ディスクリプタセットの束縛とプッシュ定数の積み込みへ渡す境界。
    pub(crate) const fn パイプラインレイアウトのハンドル(&self) -> vk::PipelineLayout {
        self.layout.レイアウトのハンドル()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: handleはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe { device.destroy_pipeline(self.handle, None) };
        self.layout.破棄する(device);
    }
}
