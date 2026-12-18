//! @explain @purpose @coupled @contract 作り直しや削除で台帳から外したUIテクスチャを、進行中のフレームが使い終えるまで預かる並び。
//! 描画束の破棄待ち(`破棄待ち束`)と同じ規律であり、預けてから進行中フレーム数ぶんの提示したフレームを経たものだけを捨てる。
//! 外したときに`device_wait_idle`で待たないのは、新しい日本語の字が出るたびにGPUの全作業の完了を待つ引っかかりを作らないためである。
//!
//! 注意: `Drop`を持たない。破棄の時機を決めるのはレンダラーのフレームの結末であり、台帳の`破棄する`が残りを捨てる。

use super::登録したuiテクスチャdef::登録したUIテクスチャ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::進行中フレーム数;
use crate::vulkan::ui::descriptor::UIテクスチャのディスクリプタ資源;

struct 破棄を待つテクスチャ {
    テクスチャ: 登録したUIテクスチャ,
    残りフレーム: usize,
}

impl 破棄を待つテクスチャ {
    // @explain 残りを1減らし、0になったらGPUから捨てて真を返す。
    fn 一フレーム進めて待ち終えたら捨てる(&mut self, device: &GPUデバイス, ディスクリプタ資源: &mut UIテクスチャのディスクリプタ資源) -> bool {
        self.残りフレーム = self.残りフレーム.saturating_sub(1);
        let 待ち終えたか = self.残りフレーム == 0;
        if 待ち終えたか {
            self.テクスチャ.破棄する(device, ディスクリプタ資源);
        }
        待ち終えたか
    }
}

pub(crate) struct UIテクスチャの破棄待ち {
    並び: Vec<破棄を待つテクスチャ>,
}

impl UIテクスチャの破棄待ち {
    pub(crate) fn empty() -> Self {
        Self { 並び: Vec::new() }
    }

    /// @explain @contract 外したテクスチャを預ける。この時点で、このテクスチャを読む描画は進行中フレーム数ぶんまで発行済みでありうる。
    pub(crate) fn 預ける(&mut self, テクスチャ: 登録したUIテクスチャ) {
        self.並び.push(破棄を待つテクスチャ {
            テクスチャ, 残りフレーム: 進行中フレーム数
        });
    }

    pub(crate) fn 件数(&self) -> usize {
        self.並び.len()
    }

    /// @contract 前提: 提示したフレーム1つにつきちょうど1回呼ぶ。残りが0になったものを捨てる。
    pub(crate) fn update(&mut self, device: &GPUデバイス, ディスクリプタ資源: &mut UIテクスチャのディスクリプタ資源) {
        self.並び.retain_mut(|待ち| !待ち.一フレーム進めて待ち終えたら捨てる(device, ディスクリプタ資源));
    }

    /// @contract @explain 前提: 呼び出し元がGPUの全作業の完了を待っている。提示が止まって`update`が呼ばれない間に溜まったものと、レンダラーの破棄で残ったものを捨てる。
    pub(crate) fn 全て破棄する(&mut self, device: &GPUデバイス, ディスクリプタ資源: &mut UIテクスチャのディスクリプタ資源) {
        for 待ち in self.並び.drain(..) {
            待ち.テクスチャ.破棄する(device, ディスクリプタ資源);
        }
    }
}
