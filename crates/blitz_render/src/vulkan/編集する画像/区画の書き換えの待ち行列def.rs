//! @explain @contract @purpose @rejected 次に描くフレームで写すまで、編集する画像の区画の書き換えを預かる待ち行列。GPUの資源を持たず、画素を写さない。
//! 区画は画素を`Arc`で共有して持つ値のまま預かるので、受け取りは区画の数に比例する表の操作だけで済む。画素を読むのは、フレームでスロットの書き込み元へ写すときだけである。
//! 同じ画像の同じ位置の区画は1つにまとめる。後の区画が前の区画を置き換え、待ち行列の中の順は前のままにする。
//! 1フレームに写すのは、受けた順に、フレームスロット1つぶんの書き込み元の容量に収まるだけである。収まらない区画は待ち行列に残し、次のフレームで前から順に写す。
//! 容量を超えた分を即時の転送(確保と完了待ち)で写さないのは、入力の経路にGPUの完了待ちを置かないためである。
//! 注意: 位置の違う区画が重なっても、待ち行列は1つにまとめない。重なった画素には、待ち行列の中で後ろにある区画が残る。

use std::collections::{BTreeMap, VecDeque};

use super::写す区画def::{今回写す範囲, 写す区画};
use crate::編集する画像def::{編集する画像の中の位置, 編集する画像の区画, 編集する画像の寸法, 編集する画像の識別子};

/// @explain 待ち行列の中で区画を1つにまとめる鍵。同じ画像の同じ位置の区画は同じ鍵になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct 区画の鍵 {
    画像: 編集する画像の識別子,
    位置: 編集する画像の中の位置,
}

pub(super) struct 区画の書き換えの待ち行列 {
    預かっている区画map: BTreeMap<区画の鍵, 編集する画像の区画>,
    受けた順list: VecDeque<区画の鍵>, // 前から順に写す
    容量バイト数: usize,              // フレームスロット1つぶんの書き込み元の長さ
}

impl 区画の書き換えの待ち行列 {
    pub(super) fn from容量(容量バイト数: usize) -> Self {
        Self {
            預かっている区画map: BTreeMap::new(),
            受けた順list: VecDeque::new(),
            容量バイト数,
        }
    }

    /// @explain @contract その寸法の区画の画素が、1フレームに写せる容量に収まるか。収まらない区画は何フレーム待っても写せない。
    pub(super) fn 容量に収まるか(&self, 寸法: 編集する画像の寸法) -> bool {
        寸法.rgba8のバイト数() <= self.容量バイト数
    }

    pub(super) fn 区画が残っているか(&self) -> bool {
        !self.受けた順list.is_empty()
    }

    /// @contract @explain 前提: どの区画も画像の寸法の内側にあり、容量に収まる(呼び出し元が確かめた)。区画を複製して預けるだけで、画素は写さない。
    pub(super) fn 受け取る(&mut self, 画像: 編集する画像の識別子, 区画list: &[編集する画像の区画]) {
        for 区画 in 区画list {
            let 鍵 = 区画の鍵 { 画像, 位置: 区画.位置() };
            if self.預かっている区画map.insert(鍵, 区画.clone()).is_none() {
                self.受けた順list.push_back(鍵);
            }
        }
    }

    /// @explain 外した画像の区画を捨てる。外した画像へは書かない。
    pub(super) fn 画像の区画を捨てる(&mut self, 画像: 編集する画像の識別子) {
        self.受けた順list.retain(|鍵| 鍵.画像 != 画像);
        self.預かっている区画map.retain(|鍵, _| 鍵.画像 != 画像);
    }

    /// @explain 前から順に、容量に収まるだけの区画の数とバイト数の合計。
    pub(super) fn calc今回写す範囲(&self) -> 今回写す範囲 {
        let mut 範囲 = 今回写す範囲::default();
        for 鍵 in &self.受けた順list {
            let バイト数 = self.預かっている区画map[鍵].寸法().rgba8のバイト数();
            if 範囲.バイト数() + バイト数 > self.容量バイト数 {
                break;
            }
            範囲 = 範囲.with区画を1つ足す(バイト数);
        }
        範囲
    }

    /// @explain 範囲の区画を前から順に、書き込み元の中に詰めて置く開始位置と組にして返す。区画の画素は預かっている区画から借りる。
    pub(super) fn iter今回写す区画(&self, 範囲: 今回写す範囲) -> impl Iterator<Item = 写す区画<'_>> {
        let mut 書き込み元の開始位置 = 0;
        self.受けた順list.iter().take(範囲.区画の数()).map(move |鍵| {
            let 区画 = &self.預かっている区画map[鍵];
            let 写す = 写す区画::from預かっている区画(鍵.画像, 区画, 書き込み元の開始位置);
            書き込み元の開始位置 += 区画.寸法().rgba8のバイト数();
            写す
        })
    }

    pub(super) fn 今回写した区画を外す(&mut self, 範囲: 今回写す範囲) {
        for 鍵 in self.受けた順list.drain(..範囲.区画の数()) {
            self.預かっている区画map.remove(&鍵);
        }
    }
}
