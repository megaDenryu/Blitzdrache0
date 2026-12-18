//! 作りかけの経路。

use std::sync::Arc;

use super::{楕円の弧, 経路, 経路の区間, 部分経路};
use crate::幾何::点;

/// @proof @contract @explain @purpose @external 作りかけの経路とは、描く操作の列が今組み立てている経路(Canvas の現在の経路)のことである。点は写した後の座標で受ける。
/// Canvas と同じく、塗る・線を引く操作の後も経路は残り、`経路を空にする` まで足し続けられる。
/// 固めた経路を控えておき、塗ってから線を引くときに同じ経路を2回作らない。経路を変えたら控えを捨てる。
/// 足すたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Debug, Default)]
pub(super) struct 作りかけの経路 {
    済んだ部分経路list: Vec<部分経路>, // 次の部分経路が始まったか閉じた部分経路
    今の始点: Option<点>,              // 今の部分経路の始点。`None` なら部分経路がまだ無い
    今の区間list: Vec<経路の区間>,
    固めた経路の控え: Option<Arc<経路>>,
}

impl 作りかけの経路 {
    /// @explain @external 経路を空にする。Canvas の `beginPath` に当たる。
    pub(super) fn 空にする(&mut self) {
        *self = Self::default();
    }

    /// @explain @external 新しい部分経路を始める。Canvas の `moveTo` に当たる。
    pub(super) fn 部分経路を始める(&mut self, 始点: 点) {
        self.今の部分経路を済ませる(false);
        self.今の始点 = Some(始点);
        self.固めた経路の控え = None;
    }

    /// @explain @contract @external 今の点から終点へ直線を足す。部分経路が無ければ、Canvas と同じく終点から部分経路を始めるだけにする。
    pub(super) fn 直線を足す(&mut self, 終点: 点) {
        if self.今の始点.is_none() {
            self.部分経路を始める(終点);
            return;
        }
        self.区間を足す(経路の区間::直線 { 終点 });
    }

    /// @explain @contract @external 曲線の区間を足す。部分経路が無ければ、Canvas と同じく最初の制御点から部分経路を始めてから足す。
    pub(super) fn 曲線を足す(&mut self, 最初の制御点: 点, 区間: 経路の区間) {
        if self.今の始点.is_none() {
            self.部分経路を始める(最初の制御点);
        }
        self.区間を足す(区間);
    }

    /// @explain @contract @external 楕円の弧を足す。Canvas と同じく、部分経路が無ければ弧の始点から始め、今の点が弧の始点と違えば弧の始点への直線を先に足す。
    pub(super) fn 楕円の弧を足す(&mut self, 弧: 楕円の弧) {
        let 弧の始点 = 弧.calc写した始点();
        match self.今の点() {
            None => self.部分経路を始める(弧の始点),
            Some(今の点) if 今の点 != 弧の始点 => self.区間を足す(経路の区間::直線 { 終点: 弧の始点 }),
            Some(_) => {}
        }
        self.区間を足す(経路の区間::楕円の弧(弧));
    }

    /// @explain @external 今の部分経路を閉じる。Canvas の `closePath` に当たり、次の区間は同じ始点から始まる新しい部分経路に足す。
    pub(super) fn 閉じる(&mut self) {
        let Some(始点) = self.今の始点 else { return };
        self.今の部分経路を済ませる(true);
        self.今の始点 = Some(始点);
        self.固めた経路の控え = None;
    }

    /// @explain @purpose 今の経路を固めた経路。控えがあれば複製せずに同じ経路を返す。
    pub(super) fn 固めた経路を取り出す(&mut self) -> Arc<経路> {
        if let Some(控え) = &self.固めた経路の控え {
            return Arc::clone(控え);
        }
        let mut 部分経路list = self.済んだ部分経路list.clone();
        if let (Some(始点), false) = (self.今の始点, self.今の区間list.is_empty()) {
            部分経路list.push(部分経路::from始点と区間list(始点, self.今の区間list.clone(), false));
        }
        let 固めた経路 = Arc::new(経路::from部分経路list(部分経路list));
        self.固めた経路の控え = Some(Arc::clone(&固めた経路));
        固めた経路
    }

    fn 今の点(&self) -> Option<点> {
        let 始点 = self.今の始点?;
        Some(self.今の区間list.last().map_or(始点, 経路の区間::calc終点))
    }

    fn 区間を足す(&mut self, 区間: 経路の区間) {
        self.今の区間list.push(区間);
        self.固めた経路の控え = None;
    }

    // @explain @purpose 今の部分経路に区間があれば済んだ部分経路へ移し、今の部分経路を無くす。区間の無い部分経路は何も描かないので捨てる。
    fn 今の部分経路を済ませる(&mut self, 閉じるか: bool) {
        let 区間list = std::mem::take(&mut self.今の区間list);
        if let (Some(始点), false) = (self.今の始点.take(), 区間list.is_empty()) {
            self.済んだ部分経路list.push(部分経路::from始点と区間list(始点, 区間list, 閉じるか));
        }
    }
}
