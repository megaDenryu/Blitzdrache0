//! 視点ごとの描画資源の表。レンダラーが持つ視点ごとの描画資源を、呼び出し側へ渡した番号の位置に並べて持つ。
//!
//! 番号の位置と世代は`番号で指す位置の並びdef`が持つ。この並びと破棄待ちの列は、ウインドウの描画先の表も同じものを使う。世代で、消した位置を次に作る視点へ使い回しても古い番号を見分ける。
//! 消されていない番号の数を数えるのは、vulkanとrendererの配下がDropを禁じていて、呼び出し側が番号を捨てたことを型で止められないためである。
//! レンダラーの破棄のときに数が0でなければ停止する(`破棄して消されていない数を返す`)。
//! 消した資源と、寸法を変えて作り直す前の中間画像と、外した描画束のこの視点の部分は、GPUの全作業の完了を待たずに破棄待ちの列へ預ける。
//! 番号の型は`視点ごとの描画資源の番号def`、3Dの絵を残しておく視点の番号の型は`残しておく3dの絵を持つ視点の番号def`、作り方は`視点ごとの描画資源の作り方def`、破棄待ちの列は`破棄待ちの列def`、3つの列の組は`視点の破棄待ちdef`、作るときの材料は`生成材料def`にある。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断22」

#[path = "視点ごとの描画資源の表def/残しておく3dの絵を持つ視点の番号def.rs"]
mod 残しておく3dの絵を持つ視点の番号def;
#[path = "視点ごとの描画資源の表def/生成材料def.rs"]
mod 生成材料def;
#[path = "視点ごとの描画資源の表def/番号で指す位置の並びdef.rs"]
pub(in crate::renderer) mod 番号で指す位置の並びdef;
#[path = "視点ごとの描画資源の表def/破棄待ちの列def.rs"]
mod 破棄待ちの列def;
#[path = "視点ごとの描画資源の表def/視点ごとの描画資源の作り方def.rs"]
mod 視点ごとの描画資源の作り方def;
#[path = "視点ごとの描画資源の表def/視点ごとの描画資源の番号def.rs"]
mod 視点ごとの描画資源の番号def;
#[path = "視点ごとの描画資源の表def/視点の破棄待ちdef.rs"]
mod 視点の破棄待ちdef;

pub use 残しておく3dの絵を持つ視点の番号def::残しておく3Dの絵を持つ視点の番号;
pub(in crate::renderer) use 生成材料def::視点ごとの描画資源の生成材料;
pub(in crate::renderer) use 破棄待ちの列def::{破棄を待つ資源, 破棄待ちの列};
pub use 視点ごとの描画資源の作り方def::{描き方, 視点ごとの描画資源の作り方};
pub use 視点ごとの描画資源の番号def::視点ごとの描画資源の番号;

use super::視点ごとの描画資源def::{束の可視ID列, 視点ごとの描画資源};
use crate::error::{レンダラーError, 視点ごとの描画資源Error};
use crate::extent::シーンの描画寸法;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;
use 番号で指す位置の並びdef::番号で指す位置の並び;
use 視点の破棄待ちdef::視点の破棄待ち;

pub(in crate::renderer) struct 視点ごとの描画資源の表 {
    位置の並び: 番号で指す位置の並び<視点ごとの描画資源>,
    生成材料: 視点ごとの描画資源の生成材料, // 生成の後に視点を作るための、シェーダーと見え方から決まる設定
    破棄待ち: 視点の破棄待ち,
}

impl 視点ごとの描画資源の表 {
    pub(in crate::renderer) fn new(生成材料: 視点ごとの描画資源の生成材料) -> Self {
        Self {
            位置の並び: 番号で指す位置の並び::default(),
            生成材料,
            破棄待ち: 視点の破棄待ち::default(),
        }
    }

    pub(in crate::renderer) fn 生成材料(&self) -> &視点ごとの描画資源の生成材料 {
        &self.生成材料
    }

    /// 空いている位置があれば使い回し、無ければ末尾へ足して、その位置を指す番号を返す。
    pub(in crate::renderer) fn 足す(&mut self, 資源: 視点ごとの描画資源) -> 視点ごとの描画資源の番号 {
        let 鍵 = self.位置の並び.足す(資源);
        視点ごとの描画資源の番号::new(鍵.位置, 鍵.世代)
    }

    /// 番号が指す視点を表から外して破棄待ちの列へ預け、その位置の世代を進める。
    pub(in crate::renderer) fn try_外して破棄待ちへ預ける(&mut self, 番号: 視点ごとの描画資源の番号) -> Result<(), 視点ごとの描画資源Error> {
        self.破棄待ち.視点を預ける(self.位置の並び.try_外す(番号.to位置と世代()).map_err(視点ごとの描画資源Error::from)?);
        Ok(())
    }

    /// 番号の世代が表のその位置の世代と同じで、その位置に視点があるときだけ位置を返す。
    pub(in crate::renderer) fn try_位置(&self, 番号: &視点ごとの描画資源の番号) -> Result<usize, 視点ごとの描画資源Error> {
        self.位置の並び.try_位置(番号.to位置と世代()).map_err(視点ごとの描画資源Error::from)
    }

    pub(in crate::renderer) fn try_参照する(&self, 番号: &視点ごとの描画資源の番号) -> Result<&視点ごとの描画資源, 視点ごとの描画資源Error> {
        Ok(self.位置の並び.位置の資源(self.try_位置(番号)?))
    }

    pub(in crate::renderer) fn try_参照するmut(&mut self, 番号: &視点ごとの描画資源の番号) -> Result<&mut 視点ごとの描画資源, 視点ごとの描画資源Error> {
        let 位置 = self.try_位置(番号)?;
        Ok(self.位置の並び.位置の資源mut(位置))
    }

    /// 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の視点(&self, 位置: usize) -> &視点ごとの描画資源 {
        self.位置の並び.位置の資源(位置)
    }

    /// 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の視点mut(&mut self, 位置: usize) -> &mut 視点ごとの描画資源 {
        self.位置の並び.位置の資源mut(位置)
    }

    /// 全視点の時間再構成の履歴を無効にする。スワップチェーンの作り直し・シェーダーと描画束の差し替え・UIだけの描画が、判断cの同じ無効化として呼ぶ(`参照: _doc/設計/時間再構成.md`「判断c」)。
    pub(in crate::renderer) fn 全視点の時間再構成の履歴を無効にする(&mut self) {
        self.位置の並び.iter生きている資源mut().for_each(|視点| 視点.中間画像mut().時間再構成の履歴を無効にする());
    }

    /// その位置の視点の中間画像を寸法へ合わせ、作り直したなら古い中間画像を破棄待ちの列へ預ける。GPUの全作業の完了は待たない。
    /// 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn try_位置の視点の中間画像を寸法へ合わせる(&mut self, 位置: usize, 転送係: ステージング経由の転送係<'_>, 寸法: シーンの描画寸法) -> Result<(), レンダラーError> {
        if let Some(古い中間画像) = self.位置の並び.位置の資源mut(位置).try_中間画像を寸法へ合わせる(転送係, &self.生成材料, 寸法)? {
            self.破棄待ち.中間画像を預ける(古い中間画像);
        }
        Ok(())
    }

    /// 外した描画束の、ある視点の可視ID列とジオメトリのセットを預ける。
    pub(in crate::renderer) fn 束の可視id列を破棄待ちへ預ける(&mut self, 可視id列: 束の可視ID列) {
        self.破棄待ち.束の可視id列を預ける(可視id列);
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

    /// 破棄待ちと、表に残っている視点をすべて破棄し、呼び出し側が消さなかった番号の数を返す。
    /// 前提: GPUの全作業の完了を待った後に、レンダラーの破棄の順から1度だけ呼ばれる。
    pub(in crate::renderer) fn 破棄して消されていない数を返す(&mut self, device: &GPUデバイス) -> usize {
        self.破棄待ちを全て破棄する(device);
        let 残っている視点 = self.位置の並び.残っている資源を全て外す();
        for 資源 in &残っている視点 {
            資源.破棄する(device);
        }
        残っている視点.len()
    }
}
