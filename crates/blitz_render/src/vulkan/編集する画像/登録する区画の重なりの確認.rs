//! @explain @contract @purpose 登録する区画の並びに、重なる2つの区画が無いことを確認する工程。受け取るのは区画の並び(どれも画像の内側にある)、返すのは最初に見つけた重なる2つの区画の位置の失敗か、重ならないことである。
//! 登録は、区画が画像の内側にあることと画素の長さの和が画像の長さと等しいことを確かめた後にこれを呼ぶ。3つが揃えば、区画は画像を重ならずに覆う。
//! 区画の寸法は自由であり、格子に揃うとは限らないため、上端と下端の縦の位置で並べて上から掃き、そのとき横に並んでいる区画の横の区間が重ならないかを見る。
//! 区画の数をnとしてn log nで済む。登録は画像を開くときと足すときの1回きりであり、フレームの経路を通らない。

use std::collections::BTreeMap;
use std::ops::Bound;

use crate::error::編集する画像の書き換えError;
use crate::編集する画像def::{編集する画像の中の位置, 編集する画像の区画};

/// @explain @contract 上から掃くときに出会う、区画の縦の端。同じ縦の位置では、下端で抜く区画を、上端で入れる区画より先に扱う(下端は含まないため、上下に接する区画は重ならない)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum 区画の縦の端 {
    下端で抜く,
    上端で入れる,
}

/// @explain 掃いている縦の位置で横に並んでいる区画1つの、右端(含まない)と位置。左端を鍵にして持つ。
#[derive(Debug, Clone, Copy)]
struct 横に並んでいる区画 {
    右端: u64,
    位置: 編集する画像の中の位置,
}

/// @contract 前提: どの区画も画像の内側にある。重なる2つの区画があれば、最初に見つけた組を断る。
pub(super) fn try_重ならないことを確かめる(区画list: &[編集する画像の区画]) -> Result<(), 編集する画像の書き換えError> {
    let mut 端list: Vec<(u64, 区画の縦の端, usize)> = Vec::with_capacity(区画list.len() * 2);
    for (並び順, 区画) in 区画list.iter().enumerate() {
        let 上端 = u64::from(区画.位置().縦());
        端list.push((上端, 区画の縦の端::上端で入れる, 並び順));
        端list.push((上端 + u64::from(区画.寸法().高さ()), 区画の縦の端::下端で抜く, 並び順));
    }
    端list.sort_unstable();
    let mut 横に並んでいる区画map: BTreeMap<u64, 横に並んでいる区画> = BTreeMap::new();
    for (_, 端, 並び順) in 端list {
        let 区画 = &区画list[並び順];
        let 左端 = u64::from(区画.位置().横());
        match 端 {
            区画の縦の端::下端で抜く => {
                横に並んでいる区画map.remove(&左端);
            }
            区画の縦の端::上端で入れる => {
                let 右端 = 左端 + u64::from(区画.寸法().幅());
                let 左隣 = 横に並んでいる区画map.range(..=左端).next_back().filter(|(_, 左隣)| 左隣.右端 > 左端);
                let 右隣 = 横に並んでいる区画map.range((Bound::Excluded(左端), Bound::Unbounded)).next().filter(|(右隣の左端, _)| **右隣の左端 < 右端);
                if let Some((_, 重なる区画)) = 左隣.or(右隣) {
                    return Err(編集する画像の書き換えError::登録する区画が重なる {
                        前の区画の位置: 重なる区画.位置,
                        後の区画の位置: 区画.位置(),
                    });
                }
                横に並んでいる区画map.insert(左端, 横に並んでいる区画 { 右端, 位置: 区画.位置() });
            }
        }
    }
    Ok(())
}
