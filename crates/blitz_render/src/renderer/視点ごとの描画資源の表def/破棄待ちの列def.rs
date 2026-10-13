//! 破棄待ちの列。GPUがまだ使っているかもしれない資源を、進行中フレーム数ぶんの提示を経るまで預かってから破棄する。
//!
//! 視点ごとの描画資源を消したとき、寸法を変えて中間画像を作り直したとき、描画束を外したときの3つが、それぞれの古い資源をここへ預ける。
//! どれもGPUの全作業の完了を待たずに済ませるためであり、預けた資源を使った送信は進行中フレーム数ぶんの提示の後には必ず終わっている。
//! 提示が止まってこの数が進まないときは、`全て破棄する`が呼び出し元の待機の後にまとめて片付ける。
//! 参照: `_doc/設計/レンダラーと表示の据え付けのAPI.md`「操作」の視点ごとの描画資源の寸法を変える・消す

use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::進行中フレーム数;

/// 破棄待ちの列へ預けられる資源。破棄する手続きを1つだけ持つ。
pub(in crate::renderer) trait 破棄を待つ資源 {
    /// 前提: 呼び出し元は、この資源を使った送信がGPUで終わったことを保証する。
    fn 破棄する(&self, device: &GPUデバイス);
}

/// 預けた資源と、破棄までに待つ残りの提示の回数の組の列。
pub(in crate::renderer) struct 破棄待ちの列<資源: 破棄を待つ資源> {
    待ち一覧: Vec<(資源, usize)>,
}

impl<資源: 破棄を待つ資源> Default for 破棄待ちの列<資源> {
    fn default() -> Self {
        Self { 待ち一覧: Vec::new() }
    }
}

impl<資源: 破棄を待つ資源> 破棄待ちの列<資源> {
    /// 進行中フレーム数ぶんの提示を待つ予約を付けて預ける。
    pub(in crate::renderer) fn 預ける(&mut self, 中身: 資源) {
        self.待ち一覧.push((中身, 進行中フレーム数));
    }

    pub(in crate::renderer) fn 件数(&self) -> usize {
        self.待ち一覧.len()
    }

    /// 提示まで到達したフレームの後に1回呼ぶ。残りを1減らし、0になった資源を破棄する。
    pub(in crate::renderer) fn update提示した後(&mut self, device: &GPUデバイス) {
        self.待ち一覧.retain_mut(|(中身, 残り)| {
            *残り = 残り.saturating_sub(1);
            if *残り > 0 {
                return true;
            }
            中身.破棄する(device);
            false
        });
    }

    /// 前提: 呼び出し元がGPUの全作業の完了を待ってから呼ぶ。
    pub(in crate::renderer) fn 全て破棄する(&mut self, device: &GPUデバイス) {
        for (中身, _) in self.待ち一覧.drain(..) {
            中身.破棄する(device);
        }
    }
}
