//! @explain @purpose @coupled UIテクスチャを読むディスクリプタセットのレイアウトと、そのセットを配るプールのlistと、セットへ結ぶ補間ごとのサンプラーを所有する資源型。
//! レイアウトの宣言はbinding0=combined image sampler(FRAGMENT)の1本だけである。
//!
//! 3つを1つの型にするのは、プールがこのレイアウトのセットだけを配り、サンプラーがこのセットへだけ結ばれるためであり、寿命も所有者も同じだからである。
//! セット1枚ぶんの割り当てと書き込みと解放は`set`にある。`set`の関数は、台帳へ登録・削除するたびに呼ばれ、
//! レイアウトとサンプラーを確保する局面(生成時の1回)と呼び出し頻度が違うためである。
//!
//! プールは1つの大きさを決め打ちせず、どのプールにも空きが無いときに1つ足す。UIテクスチャの数は、エディターが使うアイコン(大きさごとに別のテクスチャ)の数で増え、
//! 前もって上限を決められないためである。足したプールは資源を破棄するまで外さない。プールを外すと、割り当てたセット(`割り当てたUIテクスチャのセット`)が欄に持つ、配ったプールの番号がずれるためである。
//! 作り直しと削除で外したテクスチャのセットは、破棄待ちを終えるまで解放しないため、その間はプールの枠を使い続ける。
//!
//! 注意: `Drop`を持たない。破棄の順番はUIテクスチャ台帳が決める。

#[path = "descriptor/set.rs"]
mod set;
#[path = "descriptor/uiテクスチャのセットのプールdef.rs"]
mod uiテクスチャのセットのプールdef;
#[path = "descriptor/割り当てたuiテクスチャのセットdef.rs"]
mod 割り当てたuiテクスチャのセットdef;
#[path = "descriptor/補間ごとのサンプラーdef.rs"]
mod 補間ごとのサンプラーdef;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言した束縛List, 束縛番号};
use uiテクスチャのセットのプールdef::UIテクスチャのセットのプール;
use 補間ごとのサンプラーdef::補間ごとのサンプラー;

pub(crate) use 割り当てたuiテクスチャのセットdef::割り当てたUIテクスチャのセット;

/// @explain 束縛の列。UIテクスチャ1枚を読むcombined image samplerが1本だけである。
pub(super) const 束縛の宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(束縛番号::new(0), vk::DescriptorType::COMBINED_IMAGE_SAMPLER, vk::ShaderStageFlags::FRAGMENT)]);

pub(crate) struct UIテクスチャのディスクリプタ資源 {
    layout: 宣言から作ったセットレイアウト<1>,
    プールlist: Vec<UIテクスチャのセットのプール>, // 最初のテクスチャを登録するときに1つ目を作る
    サンプラー: 補間ごとのサンプラー,
}

impl UIテクスチャのディスクリプタ資源 {
    pub(crate) fn try_確保する(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let サンプラー = 補間ごとのサンプラー::try_確保する(確保係)?;
        match 束縛の宣言.try_セットレイアウトを確保する(device) {
            Ok(layout) => Ok(Self {
                layout, プールlist: Vec::new(), サンプラー
            }),
            Err(エラー) => {
                サンプラー.破棄する(device);
                Err(エラー)
            }
        }
    }

    /// @explain UIパイプラインの宣言へ渡す境界。
    pub(crate) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    /// 注意: プールの破棄が残存セットの解放を暗黙に行う。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        for プール in &self.プールlist {
            プール.破棄する(device);
        }
        self.layout.破棄する(device);
        self.サンプラー.破棄する(device);
    }
}
