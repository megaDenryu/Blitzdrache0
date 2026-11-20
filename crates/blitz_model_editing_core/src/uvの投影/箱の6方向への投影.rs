//! 箱の6方向への投影: メッシュの全部の面の角へ、初めの UV を付ける計算(判断7)。
//! 面ごとに、表の向きの成分の絶対値が最大の軸とその符号で投影の方向を選び、面の角の位置をその方向の平面へ写す。同じ方向で辺を共有する面を1つの島にまとめ、全部の島に同じ縮尺を掛けて、マス目のマスへ1つずつ置く。
//! 表の向きが決まらない面(面積が0の面)の面の角は未設定にし、どの島にも入れない。余白とマス目の並べ方は計算の定数であり、保存しない。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/作戦の案.md` の3節「決めを数式まで詰めたもの」、`境目の契約の設計.md` の判断7。

use std::collections::{HashMap, HashSet};

use super::{島の並べ方, 島を置くマス, 投影した島, 投影の方向, 面のつながり};
use crate::{位相つきのメッシュ, 面の角のUV, 面の番号, 頂点の番号};

// メッシュの面の角の並び順の、6方向へ投影した UV の列を返す。
pub(crate) fn calc6方向へ投影したuvlist(メッシュ: &位相つきのメッシュ) -> Vec<面の角のUV> {
    let mut uvlist = vec![面の角のUV::未設定; メッシュ.calc面の角の数()];
    let 島list = calc投影した島list(メッシュ);
    let Some(最大の大きさ) = 島list.iter().map(投影した島::calc大きさ).reduce(f64::max) else {
        return uvlist;
    };
    let マスlist = calc島を置くマスlist(&島list);
    let 続きの島の数 = match u32::try_from(マスlist.iter().filter(|マス| matches!(マス, 島を置くマス::続きのマス { .. })).count()) {
        Ok(数) => 数,
        Err(理由) => panic!("島の数は、層の計算の頂点数の上限から u32 に収まる不変条件が破れている: {理由}"),
    };
    let 並べ方 = 島の並べ方::from続きの島の数と最大の大きさ(続きの島の数, 最大の大きさ);
    for (島, マス) in 島list.iter().zip(マスlist) {
        for (番号, 位置) in 島.iter置いたuvの位置(&並べ方, マス) {
            uvlist[番号.添字()] = 面の角のUV::置いた(位置);
        }
    }
    uvlist
}

// 島ごとに置くマスを、島の順に決める。方向ごとの1つ目の島は方向で決まるマスへ、2つ目からは続きのマスへ、島の順に置く。
fn calc島を置くマスlist(島list: &[投影した島]) -> Vec<島を置くマス> {
    let mut 置いた方向set = HashSet::new();
    let mut 続きの数: u32 = 0;
    島list
        .iter()
        .map(|島| {
            if 置いた方向set.insert(島.方向()) {
                島を置くマス::方向の初めのマス(島.方向())
            } else {
                let マス = 島を置くマス::続きのマス { 何番目: 続きの数 };
                続きの数 += 1;
                マス
            }
        })
        .collect()
}

// 面ごとに投影の方向を選び、同じ方向で辺を共有する面を1つの島にまとめる。島の順は、島に入る一番小さい面の番号の順である。
fn calc投影した島list(メッシュ: &位相つきのメッシュ) -> Vec<投影した島> {
    let 方向list: Vec<Option<投影の方向>> = メッシュ
        .iter面の番号と面()
        .map(|(番号, _)| メッシュ.try_calc面の法線(番号).ok().map(|向き| 投影の方向::from面の向き(&向き)))
        .collect();
    let mut つながり = calc同じ方向で辺を共有する面のつながり(メッシュ, &方向list);
    let mut 代表ごとの島の添字map: HashMap<usize, usize> = HashMap::new();
    let mut 島の材料list = Vec::new();
    for (面の角, 面, 頂点) in メッシュ.iter面の角() {
        let Some(方向) = 方向list[面.添字()] else {
            continue;
        };
        let 代表 = つながり.find組の代表(面);
        let 島の添字 = *代表ごとの島の添字map.entry(代表).or_insert_with(|| {
            島の材料list.push((方向, Vec::new()));
            島の材料list.len() - 1
        });
        島の材料list[島の添字].1.push((面の角, 方向.calc投影した点(メッシュ.頂点(頂点).位置())));
    }
    島の材料list.into_iter().map(|(方向, 面の角list)| 投影した島::from方向と面の角list(方向, 面の角list)).collect()
}

// 向きを持つ面どうしで、同じ投影の方向を選び、両端が同じ辺(向きは問わない)を持つ面をつなぐ。
fn calc同じ方向で辺を共有する面のつながり(メッシュ: &位相つきのメッシュ, 方向list: &[Option<投影の方向>]) -> 面のつながり {
    let mut つながり = 面のつながり::from面の数(方向list.len());
    let mut 辺ごとの最初の面map: HashMap<(頂点の番号, 頂点の番号, 投影の方向), 面の番号> = HashMap::new();
    for (面, メッシュの面) in メッシュ.iter面の番号と面() {
        let Some(方向) = 方向list[面.添字()] else {
            continue;
        };
        let 角list = メッシュの面.角list();
        for (始点, 終点) in 角list.iter().zip(角list.iter().cycle().skip(1)) {
            let 鍵 = (*始点.min(終点), *始点.max(終点), 方向);
            match 辺ごとの最初の面map.get(&鍵) {
                Some(最初の面) => つながり.setつないだ(*最初の面, 面),
                None => {
                    辺ごとの最初の面map.insert(鍵, 面);
                }
            }
        }
    }
    つながり
}
