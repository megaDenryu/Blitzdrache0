//! 名前の重なり: 進行の定義の1つの一覧の中で、同じ名前が2か所以上に並んでいること。

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の名前, 章の名前};

/// 名前の重なりとは、章の一覧か時間帯の一覧の中で、同じ名前が2か所以上に並んでいることである。名前から番号を1つに決められなくなる。位置は一覧での0から数えた位置であり、小さい順に並ぶ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 名前の重なり {
    /// 章の一覧の中で、同じ名前が2か所以上に並んでいる。
    章の名前が重なる {
        /// 重なった名前。
        名前: 章の名前,
        /// 名前が並んでいる、章の一覧での位置の全部。
        位置list: Vec<usize>,
    },
    /// 時間帯の一覧の中で、同じ名前が2か所以上に並んでいる。
    時間帯の名前が重なる {
        /// 重なった名前。
        名前: 時間帯の名前,
        /// 名前が並んでいる、時間帯の一覧での位置の全部。
        位置list: Vec<usize>,
    },
}

impl M不変Data for 名前の重なり {}
impl MValueObject for 名前の重なり {}

impl 名前の重なり {
    // 章の一覧を調べ、重なった名前ごとに1件を、最初に現れた位置の順に返す。
    pub(crate) fn find章の重なり(章list: &[章の名前]) -> Vec<Self> {
        find重なる位置list(章list)
            .into_iter()
            .filter_map(|位置list| {
                let 名前 = 章list.get(*位置list.first()?)?.clone();
                Some(Self::章の名前が重なる { 名前, 位置list })
            })
            .collect()
    }

    // 時間帯の一覧を調べ、重なった名前ごとに1件を、最初に現れた位置の順に返す。
    pub(crate) fn find時間帯の重なり(時間帯list: &[時間帯の名前]) -> Vec<Self> {
        find重なる位置list(時間帯list)
            .into_iter()
            .filter_map(|位置list| {
                let 名前 = 時間帯list.get(*位置list.first()?)?.clone();
                Some(Self::時間帯の名前が重なる { 名前, 位置list })
            })
            .collect()
    }
}

impl fmt::Display for 名前の重なり {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::章の名前が重なる { 名前, 位置list } => write!(書き先, "章の名前 {} が章の一覧の{}で重なっている", 名前.文字列(), to何番目かの表示(位置list)),
            Self::時間帯の名前が重なる { 名前, 位置list } => write!(書き先, "時間帯の名前 {} が時間帯の一覧の{}で重なっている", 名前.文字列(), to何番目かの表示(位置list)),
        }
    }
}

// 一覧での0から数えた位置を、1から数える「N番目」にして並べる。
fn to何番目かの表示(位置list: &[usize]) -> String {
    位置list.iter().map(|位置| format!("{}番目", 位置 + 1)).collect::<Vec<_>>().join("と")
}

// 同じ値が2か所以上に並んでいる要素ごとに、その位置の全部を、最初の位置の昇順で返す。
fn find重なる位置list<T: Eq + Hash>(list: &[T]) -> Vec<Vec<usize>> {
    let mut 値ごとの位置map: HashMap<&T, Vec<usize>> = HashMap::new();
    for (位置, 値) in list.iter().enumerate() {
        値ごとの位置map.entry(値).or_default().push(位置);
    }
    let mut 組list: Vec<Vec<usize>> = 値ごとの位置map.into_values().filter(|位置list| 位置list.len() >= 2).collect();
    組list.sort();
    組list
}
