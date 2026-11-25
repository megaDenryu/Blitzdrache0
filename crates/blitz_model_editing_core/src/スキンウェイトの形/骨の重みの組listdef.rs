//! 骨の重みの組List: 頂点1つの骨の重みの組の列。組が4つまでなら確保せずに持ち、5つ以上なら共有して持つので、複製するときに確保しない。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, 共有される骨の重みの組List, 骨の重みの組};
use crate::骨の識別子;

// 確保せずに持つ組の数の上限。ゲームの形の変形に使う骨の数の上限と同じであり、筆で塗った頂点のほとんどはこの中に収まる。
const 確保せずに持つ組の数: usize = 4;

/// 骨の重みの組Listとは、頂点1つの骨の重みの組を、作った側が決めた順に並べた列のことである。
/// 組が4つまでなら配列に持ち、5つ以上なら `Arc` で共有して持つ。属性を流すたびに頂点の数だけ確保と解放をしないためである。どちらの持ち方でも、読む側には同じ列(スライス)として見え、複製は確保しない。持ち方は組の数だけで決まり、同じ列は同じ持ち方になる。
#[derive(Debug, Clone)]
pub(super) enum 骨の重みの組List {
    配列に持つ { 組list: [骨の重みの組; 確保せずに持つ組の数], 数: usize }, // 先頭から数だけが組。残りは重み0の組で埋める
    共有して持つ(Arc<共有される骨の重みの組List>),                          // 組が5つ以上
}

impl M不変Data for 骨の重みの組List {}
impl MValueObject for 骨の重みの組List {}

impl PartialEq for 骨の重みの組List {
    fn eq(&self, 他: &Self) -> bool {
        self.組list() == 他.組list()
    }
}

impl FromIterator<骨の重みの組> for 骨の重みの組List {
    // 組を順に受け取り、4つまでは配列に、5つ目を受け取ったら確保した列へ移して共有して持つ。
    fn from_iter<I: IntoIterator<Item = 骨の重みの組>>(組iter: I) -> Self {
        let mut 組list = [骨の重みの組::from骨と重み(骨の識別子::from番号(0), スキンの重み::zero()); 確保せずに持つ組の数];
        let mut 数 = 0;
        let mut 組iter = 組iter.into_iter();
        while let Some(組) = 組iter.next() {
            let Some(空き) = 組list.get_mut(数) else {
                let mut 確保した列 = Vec::with_capacity(確保せずに持つ組の数 * 2);
                確保した列.extend_from_slice(&組list);
                確保した列.push(組);
                確保した列.extend(組iter);
                return Self::共有して持つ(Arc::new(共有される骨の重みの組List::from組list(確保した列)));
            };
            *空き = 組;
            数 += 1;
        }
        Self::配列に持つ { 組list, 数 }
    }
}

impl 骨の重みの組List {
    // 骨の重みの組の列。
    pub(super) fn 組list(&self) -> &[骨の重みの組] {
        match self {
            Self::配列に持つ { 組list, 数 } => &組list[..*数],
            Self::共有して持つ(組list) => 組list.組list(),
        }
    }
}
