//! @explain 名前付きの画像Map: モデルが持つ画像を、画像の識別子から名前付きの画像の `Arc` への表で持つ値。次に発行する画像の識別子も持つ。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{名前付きの画像, 画像の識別子};

/// @explain @contract 名前付きの画像Mapとは、モデル全体の値の1つであり、画像の識別子から名前付きの画像の `Arc` への表と、次に発行する画像の識別子の組のことである。層の積み重ねの外に持ち、どの層の計算にも入らない。
/// 画像は16枚まで持つ。画像ごとに `Arc` で持つので、1枚を変えた表を作っても、ほかの画像は共有する。新しいモデル(`Default`)の表は空である。
#[derive(Debug, Clone, Default)]
pub struct 名前付きの画像Map {
    画像map: BTreeMap<画像の識別子, Arc<名前付きの画像>>,
    次に発行する識別子: 画像の識別子,
}

impl M不変Data for 名前付きの画像Map {}
impl MValueObject for 名前付きの画像Map {}

impl PartialEq for 名前付きの画像Map {
    fn eq(&self, 他: &Self) -> bool {
        self.次に発行する識別子 == 他.次に発行する識別子
            && self.画像map.len() == 他.画像map.len()
            && self
                .画像map
                .iter()
                .zip(&他.画像map)
                .all(|((識別子, 画像), (他の識別子, 他の画像))| 識別子 == 他の識別子 && (Arc::ptr_eq(画像, 他の画像) || 画像 == 他の画像))
    }
}

impl 名前付きの画像Map {
    /// @contract @purpose 1つのモデルが持てる画像の数の上限。4096四方の画像16枚で原寸の画素は 1 GiB である。
    pub const 画像の数の上限: usize = 16;

    pub fn find画像(&self, 画像: 画像の識別子) -> Option<&Arc<名前付きの画像>> {
        self.画像map.get(&画像)
    }

    /// @explain 画像を識別子の順に取り出す。
    pub fn iter画像(&self) -> impl Iterator<Item = (画像の識別子, &Arc<名前付きの画像>)> {
        self.画像map.iter().map(|(識別子, 画像)| (*識別子, 画像))
    }

    pub fn 画像の数(&self) -> usize {
        self.画像map.len()
    }

    pub fn 次に発行する識別子(&self) -> 画像の識別子 {
        self.次に発行する識別子
    }

    // @explain @contract 保存の形から読んだ表と次に発行する識別子から作る。
    // 前提: 画像の数は上限以下であり、どの識別子も次に発行する識別子より小さい。読む側が確認してから渡す。
    pub(crate) fn from画像mapと次に発行する識別子(画像map: BTreeMap<画像の識別子, Arc<名前付きの画像>>, 次に発行する識別子: 画像の識別子) -> Self {
        assert!(画像map.len() <= Self::画像の数の上限, "読んだ画像の数は上限以下のはずである(読む側の確認が破れた)");
        assert!(画像map.keys().all(|識別子| *識別子 < 次に発行する識別子), "読んだ画像の識別子は次に発行する識別子より小さいはずである(読む側の確認が破れた)");
        Self { 画像map, 次に発行する識別子 }
    }

    // @explain @contract 画像を足し、次に発行する識別子を進めた表。前提: 識別子は次に発行する識別子であり、上限の確認を通っている。
    #[must_use]
    pub(crate) fn with画像を足した(&self, 画像: 画像の識別子, 名前付きの画像: 名前付きの画像) -> Self {
        let mut 画像map = self.画像map.clone();
        画像map.insert(画像, Arc::new(名前付きの画像));
        Self {
            画像map,
            次に発行する識別子: 画像.calc次の識別子(),
        }
    }

    // @explain @contract 画像を消した表。消した識別子は使い回さないので、次に発行する識別子は変えない。
    #[must_use]
    pub(crate) fn with画像を消した(&self, 画像: 画像の識別子) -> Self {
        let mut 画像map = self.画像map.clone();
        画像map.remove(&画像);
        Self {
            画像map,
            次に発行する識別子: self.次に発行する識別子,
        }
    }

    // @explain @contract 識別子の画像を、新しい名前付きの画像へ置き換えた表。ほかの画像の `Arc` は共有する。前提: 識別子の画像がある。
    #[must_use]
    pub(crate) fn with画像を置き換えた(&self, 画像: 画像の識別子, 名前付きの画像: 名前付きの画像) -> Self {
        let mut 画像map = self.画像map.clone();
        画像map.insert(画像, Arc::new(名前付きの画像));
        Self {
            画像map,
            次に発行する識別子: self.次に発行する識別子,
        }
    }
}
