//! 面の角List: メッシュの面1つの角を、角の頂点の番号で並べた列。角が4つまでの面は確保せずに持つ。

use blitz_design::{MValueObject, M不変Data};

use super::頂点の番号;

// 確保せずに持つ角の数の上限。三角形と四角形の面は、メッシュの面のほとんどを占める。
const 確保せずに持つ角の数: usize = 4;

/// 面の角Listとは、メッシュの面1つの角を、角の頂点の番号で、面を表から見て反時計回りに並べた列のことである。
/// 角が4つまでなら配列に持ち、5つ以上なら確保した列に持つ。メッシュを作るたびに面の数だけ確保と解放をしないためである。どちらの持ち方でも、読む側には同じ列(スライス)として見える。持ち方は角の数だけで決まり、同じ列は同じ持ち方になる。
#[derive(Debug, Clone)]
pub(super) enum 面の角List {
    配列に持つ { 角list: [頂点の番号; 確保せずに持つ角の数], 数: usize }, // 先頭から数だけが角。残りは零の番号で埋める
    確保して持つ(Vec<頂点の番号>),                                        // 角が5つ以上
}

impl M不変Data for 面の角List {}
impl MValueObject for 面の角List {}

impl PartialEq for 面の角List {
    fn eq(&self, 他: &Self) -> bool {
        self.角list() == 他.角list()
    }
}

impl FromIterator<頂点の番号> for 面の角List {
    // 角を順に受け取り、4つまでは配列に、5つ目を受け取ったら確保した列へ移して持つ。
    fn from_iter<I: IntoIterator<Item = 頂点の番号>>(角iter: I) -> Self {
        let mut 角list = [頂点の番号::from添字(0); 確保せずに持つ角の数];
        let mut 数 = 0;
        let mut 角iter = 角iter.into_iter();
        while let Some(角) = 角iter.next() {
            let Some(空き) = 角list.get_mut(数) else {
                let mut 確保した列 = Vec::with_capacity(確保せずに持つ角の数 * 2);
                確保した列.extend_from_slice(&角list);
                確保した列.push(角);
                確保した列.extend(角iter);
                return Self::確保して持つ(確保した列);
            };
            *空き = 角;
            数 += 1;
        }
        Self::配列に持つ { 角list, 数 }
    }
}

impl 面の角List {
    /// 角の頂点の番号の列。面を表から見て反時計回りである。
    pub(super) fn 角list(&self) -> &[頂点の番号] {
        match self {
            Self::配列に持つ { 角list, 数 } => &角list[..*数],
            Self::確保して持つ(角list) => 角list,
        }
    }
}
