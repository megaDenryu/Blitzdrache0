//! 取り込んだメッシュ: 外の形式(glTF など)から取り込んだ形の頂点の位置の列と、頂点の番号で角を並べた面の列。元の形の層の選択肢の1つが持つ。

use blitz_design::M共有される不変Data;
use blitz_math::{ローカル, 位置};

use super::{取り込んだメッシュの生成Error, 取り込んだ面の番号, 取り込んだ頂点の番号};
use crate::層の計算の結果;

/// 取り込んだメッシュとは、外の形式から取り込んだ形の、頂点の位置(モデルの空間の位置)の列と、頂点の番号で角を並べた面の列のことである。角は、面を外から見て反時計回りに並べる。
/// 不変条件は、面が1つ以上あり、どの面も角が3つ以上で同じ頂点を2回使わず列の中の頂点だけを指し、どの頂点も1つ以上の面から使われ、位置がどれも有限であり、頂点の数が1回の計算で作るメッシュの頂点数の上限以下であることである。作るときに確かめる。
/// 数十万の頂点を持ちうる大きい値なので、元の形の層は `Arc` で持ち、`Clone` を持たない。面の角は1本の列に詰め、面ごとの終わりの位置を別の列に持つ。面ごとに列を確保しないためである。
#[derive(Debug, PartialEq)]
pub struct 取り込んだメッシュ {
    頂点の位置list: Vec<位置<ローカル>>,
    角list: Vec<取り込んだ頂点の番号>, // 全部の面の角を、面の順・面の中の角の順に詰めた列
    面の終わりlist: Vec<usize>,        // 面ごとの、角の列の中の終わりの位置(その面の角を含まない最初の位置)
}

impl M共有される不変Data for 取り込んだメッシュ {}

// 位置はどれも有限であることを作るときに確かめているので、位置の `==` は同値関係であり、`Eq` を実装できる。`Eq` を持つと、`Arc<取り込んだメッシュ>` どうしの `==` は、同じ `Arc` なら中身を比べずに等しいとする(標準ライブラリの `Arc` の `PartialEq` の約束)。元の形の層を比べるたびに数十万の頂点を比べないためである。
impl Eq for 取り込んだメッシュ {}

impl 取り込んだメッシュ {
    /// 頂点の位置の列と、頂点の番号で角を並べた面の列から作る。不変条件を破っていれば、最初に見つけた理由を返す。
    pub fn try_from頂点と面(頂点の位置list: Vec<位置<ローカル>>, 面list: Vec<Vec<取り込んだ頂点の番号>>) -> Result<Self, 取り込んだメッシュの生成Error> {
        let 上限 = 層の計算の結果::計算したメッシュの頂点数の上限;
        if !u64::try_from(頂点の位置list.len()).is_ok_and(|頂点の数| 頂点の数 <= 上限) {
            return Err(取り込んだメッシュの生成Error::頂点が多すぎる { 頂点の数: 頂点の位置list.len(), 上限 });
        }
        if 面list.is_empty() {
            return Err(取り込んだメッシュの生成Error::面が無い);
        }
        if u32::try_from(面list.len()).is_err() {
            return Err(取り込んだメッシュの生成Error::面が多すぎる { 面の数: 面list.len() });
        }
        if let Some(添字) = 頂点の位置list.iter().position(|位置| !位置.有限か()) {
            return Err(取り込んだメッシュの生成Error::位置が有限でない { 頂点: to頂点の番号(添字) });
        }
        let (角list, 面の終わりlist) = try_to詰めた角list(&面list, 頂点の位置list.len())?;
        Ok(Self { 頂点の位置list, 角list, 面の終わりlist })
    }

    /// 頂点の数。
    pub fn 頂点の数(&self) -> usize {
        self.頂点の位置list.len()
    }

    /// 面の数。
    pub fn 面の数(&self) -> usize {
        self.面の終わりlist.len()
    }

    /// 頂点の位置の列。頂点の番号の順である。
    pub fn 頂点の位置list(&self) -> &[位置<ローカル>] {
        &self.頂点の位置list
    }

    /// 面ごとの角の列を、面の番号の順に取り出す。角は面を外から見て反時計回りの順である。
    pub fn iter面の角list(&self) -> impl Iterator<Item = &[取り込んだ頂点の番号]> + '_ {
        self.面の終わりlist.iter().scan(0, |始まり, &終わり| {
            let 角 = &self.角list[*始まり..終わり];
            *始まり = 終わり;
            Some(角)
        })
    }

    /// 面の角の総数。全部の面の角の数の和である。
    pub fn 面の角の数(&self) -> usize {
        self.角list.len()
    }
}

// 面の列を確かめて、角を1本の列に詰め、面ごとの終わりの位置の列を作る。頂点ごとに最後に使った面を覚え、同じ面の中で2回使った頂点と、どの面からも使われない頂点を1回の走査で見つける。
fn try_to詰めた角list(面list: &[Vec<取り込んだ頂点の番号>], 頂点の数: usize) -> Result<(Vec<取り込んだ頂点の番号>, Vec<usize>), 取り込んだメッシュの生成Error> {
    let mut 最後に使った面list: Vec<Option<取り込んだ面の番号>> = vec![None; 頂点の数];
    let mut 角list = Vec::with_capacity(面list.iter().map(Vec::len).sum());
    let mut 面の終わりlist = Vec::with_capacity(面list.len());
    for (添字, 角の頂点list) in 面list.iter().enumerate() {
        let 面 = to面の番号(添字);
        if 角の頂点list.len() < 3 {
            return Err(取り込んだメッシュの生成Error::面の角が3つに満たない { 面, 角の数: 角の頂点list.len() });
        }
        for 頂点 in 角の頂点list {
            let Some(最後に使った面) = 最後に使った面list.get_mut(頂点.添字()) else {
                return Err(取り込んだメッシュの生成Error::面の角が頂点の列の外を指す { 面, 頂点: *頂点, 頂点の数 });
            };
            if *最後に使った面 == Some(面) {
                return Err(取り込んだメッシュの生成Error::面が同じ頂点を2回使う { 面, 頂点: *頂点 });
            }
            *最後に使った面 = Some(面);
        }
        角list.extend_from_slice(角の頂点list);
        面の終わりlist.push(角list.len());
    }
    match 最後に使った面list.iter().position(Option::is_none) {
        Some(添字) => Err(取り込んだメッシュの生成Error::使われない頂点がある { 頂点: to頂点の番号(添字) }),
        None => Ok((角list, 面の終わりlist)),
    }
}

// 頂点の列の添字を頂点の番号にする。頂点の数は上限(u32 に収まる)以下であることを先に確かめているので、収まらなければプログラムの誤りとして panic する。
fn to頂点の番号(添字: usize) -> 取り込んだ頂点の番号 {
    match u32::try_from(添字) {
        Ok(番号) => 取り込んだ頂点の番号::from番号(番号),
        Err(_) => panic!("頂点の数を上限以下と確かめた後の添字は u32 に収まるはずである"),
    }
}

// 面の列の添字を面の番号にする。面の数が u32 に収まることを先に確かめているので、収まらなければプログラムの誤りとして panic する。
pub(super) fn to面の番号(添字: usize) -> 取り込んだ面の番号 {
    match u32::try_from(添字) {
        Ok(番号) => 取り込んだ面の番号::from番号(番号),
        Err(_) => panic!("面の数が u32 に収まると確かめた後の添字は u32 に収まるはずである"),
    }
}

#[cfg(test)]
#[path = "取り込んだメッシュdef/取り込んだメッシュ足場tests.rs"]
mod 取り込んだメッシュ足場tests;
