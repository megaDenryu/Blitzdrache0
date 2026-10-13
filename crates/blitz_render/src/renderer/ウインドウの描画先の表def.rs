//! ウインドウの描画先の表。レンダラーが持つすべてのウインドウの描画先の持ち主であり、メインのウインドウの描画先を直接持ち、メインでないウインドウの描画先を呼び出し側へ渡した番号の位置に並べて持ち、消したウインドウの描画先と、作り直しで退役させた古いスワップチェーンを破棄待ちの列で預かる。
//!
//! メインのウインドウの描画先は番号の位置の並びに入れず、表が直接持つ。ゲームはメインのウインドウだけを使い、番号を確かめずに描くためである。メインのウインドウのスワップチェーンを作り直したときの古い資源も、この表の破棄待ちの列へ預ける。
//! レンダラーの描画の各工程は、ウインドウの描画先を在りかで引くとき、この表だけを借りる。
//! 消されていない番号の数を数えるのは、vulkanとrendererの配下がDropを禁じていて、呼び出し側が番号を捨てたことを型で止められないためである。レンダラーの破棄のときに数が0でなければ停止する。
//! 番号の型は`ウインドウの描画先の番号def`、破棄待ちの列へ預ける資源は`退役したウインドウの資源def`、そのフレームに描くウインドウがメインか表のどの位置かは`ウインドウの在りかdef`、作る・消す公開の入口は`ウインドウの描画先の出し入れ`にある。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断22」、`_doc/設計/レンダラーと表示の据え付けのAPI.md`「操作」の「ウインドウの描画先を作る・消す」

#[path = "ウインドウの描画先の表def/ウインドウの在りかdef.rs"]
mod ウインドウの在りかdef;
#[path = "ウインドウの描画先の表def/ウインドウの描画先の出し入れ.rs"]
mod ウインドウの描画先の出し入れ;
#[path = "ウインドウの描画先の表def/ウインドウの描画先の番号def.rs"]
mod ウインドウの描画先の番号def;
#[path = "ウインドウの描画先の表def/退役したウインドウの資源def.rs"]
mod 退役したウインドウの資源def;

pub(in crate::renderer) use ウインドウの在りかdef::ウインドウの在りか;
pub use ウインドウの描画先の番号def::ウインドウの描画先の番号;

use super::ウインドウの描画先def::ウインドウの描画先;
use super::視点ごとの描画資源の表def::番号で指す位置の並びdef::{古い番号, 番号で指す位置の並び};
use super::視点ごとの描画資源の表def::破棄待ちの列;
use crate::error::{ウインドウの描画先Error, レンダラーError};
use crate::extent::非ゼロ寸法;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::gpuデバイス::GPUデバイス;
use 退役したウインドウの資源def::{退役したウインドウの資源, 退役したウインドウの資源の中身};

pub(in crate::renderer) struct ウインドウの描画先の表 {
    メイン: ウインドウの描画先, // レンダラーを作るときに渡されたメインのウインドウの描画先
    位置の並び: 番号で指す位置の並び<ウインドウの描画先>,
    破棄待ち: 破棄待ちの列<退役したウインドウの資源>,
}

impl ウインドウの描画先の表 {
    pub(in crate::renderer) fn new(メイン: ウインドウの描画先) -> Self {
        Self {
            メイン,
            位置の並び: 番号で指す位置の並び::default(),
            破棄待ち: 破棄待ちの列::default(),
        }
    }

    pub(in crate::renderer) fn メイン(&self) -> &ウインドウの描画先 {
        &self.メイン
    }

    pub(in crate::renderer) fn メインmut(&mut self) -> &mut ウインドウの描画先 {
        &mut self.メイン
    }

    /// 空いている位置があれば使い回し、無ければ末尾へ足して、その位置を指す番号を返す。
    pub(in crate::renderer) fn 足す(&mut self, 描画先: ウインドウの描画先) -> ウインドウの描画先の番号 {
        ウインドウの描画先の番号::from位置と世代(self.位置の並び.足す(描画先))
    }

    /// 番号が指すウインドウの描画先を表から外して破棄待ちの列へ預け、その位置の世代を進める。
    pub(in crate::renderer) fn try_外して破棄待ちへ預ける(&mut self, 番号: ウインドウの描画先の番号, swapchain_loader: &ash::khr::swapchain::Device) -> Result<(), ウインドウの描画先Error> {
        let 描画先 = self.位置の並び.try_外す(番号.to位置と世代()).map_err(to古い番号error)?;
        self.破棄待ち
            .提示に使った資源を預ける(退役したウインドウの資源::new(退役したウインドウの資源の中身::ウインドウの描画先(Box::new(描画先)), swapchain_loader));
        Ok(())
    }

    /// 在りかのウインドウのスワップチェーンと提示同期を作り直し、古い資源を破棄待ちの列へ預ける。GPUの全作業の完了を待たない。
    pub(in crate::renderer) fn try_スワップチェーンを作り直す(&mut self, 在りか: ウインドウの在りか, 装置: &GPUの装置, 要求寸法: 非ゼロ寸法) -> Result<(), レンダラーError> {
        let 退役 = self.描画先mut(在りか).try_作り直す(装置, 要求寸法)?;
        self.破棄待ち.提示に使った資源を預ける(退役したウインドウの資源::new(退役したウインドウの資源の中身::提示資源(退役), 装置.swapchain_loader()));
        Ok(())
    }

    /// 番号の世代が表のその位置の世代と同じで、その位置にウインドウの描画先があるときだけ位置を返す。
    pub(in crate::renderer) fn try_位置(&self, 番号: &ウインドウの描画先の番号) -> Result<usize, ウインドウの描画先Error> {
        self.位置の並び.try_位置(番号.to位置と世代()).map_err(to古い番号error)
    }

    pub(in crate::renderer) fn 破棄待ちの件数(&self) -> usize {
        self.破棄待ち.件数()
    }

    /// 提示まで到達したフレームの後に1回呼ぶ。
    pub(in crate::renderer) fn update提示した後(&mut self, device: &GPUデバイス) {
        self.破棄待ち.update提示した後(device);
    }

    /// 前提: 呼び出し元がGPUの全作業の完了を待ってから呼ぶ。
    pub(in crate::renderer) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        self.破棄待ち.全て破棄する(device);
    }

    /// メインのウインドウの描画先を破棄する。
    /// 前提: `破棄して消されていない数を返す`の後に、レンダラーの破棄の順から1度だけ呼ばれる。
    pub(in crate::renderer) fn メインを破棄する(&self, device: &GPUデバイス, swapchain_loader: &ash::khr::swapchain::Device) {
        self.メイン.破棄する(device, swapchain_loader);
    }

    /// 破棄待ちと、表に残っているメインでないウインドウの描画先をすべて破棄し、呼び出し側が消さなかった番号の数を返す。
    /// 前提: GPUの全作業の完了を待った後に、レンダラーの破棄の順から1度だけ呼ばれる。
    pub(in crate::renderer) fn 破棄して消されていない数を返す(&mut self, device: &GPUデバイス, swapchain_loader: &ash::khr::swapchain::Device) -> usize {
        self.破棄待ちを全て破棄する(device);
        let 残っている描画先 = self.位置の並び.残っている資源を全て外す();
        for 描画先 in &残っている描画先 {
            描画先.破棄する(device, swapchain_loader);
        }
        残っている描画先.len()
    }
}

fn to古い番号error(古い: 古い番号) -> ウインドウの描画先Error {
    ウインドウの描画先Error::古い番号 {
        位置: 古い.位置,
        番号の世代: 古い.番号の世代,
        表の世代: 古い.表の世代,
    }
}
