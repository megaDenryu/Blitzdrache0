//! タイムラインのトラック。箱と印を横に並べる行であり、同じトラックの箱どうしが重ならないことをこの型の構築が保証する。

use blitz_design::{MValueObject, M不変Data};

use crate::{トラックの名前, 印, 種類の名前, 箱, 箱の番号};

/// トラックとは、名前と、動かす種類の名前(無くてよい)と、箱の並びと、印の並びを持つ行のことである。
/// 箱どうしは重ならない。印は箱と重なってよく、印どうしは同じ時刻にあってよい。トラックが動かす物は持たない。1つのタイムラインを複数の場面で使い回すため、結び付け先は使う側の場面が持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct トラック {
    名前: トラックの名前,
    種類: Option<種類の名前>,
    箱list: Vec<箱>,
    印list: Vec<印>,
}

impl M不変Data for トラック {}
impl MValueObject for トラック {}

impl トラック {
    /// 名前と種類の名前と箱の並びと印の並びから、トラックを作る。箱どうしが重なっていれば失敗する。箱と印の並びの順は保つ。
    pub fn try_from名前と種類と箱と印(名前: トラックの名前, 種類: Option<種類の名前>, 箱list: Vec<箱>, 印list: Vec<印>) -> Result<Self, トラックの生成Error> {
        check箱が重ならない(&箱list)?;
        Ok(Self { 名前, 種類, 箱list, 印list })
    }

    /// トラックの名前。
    pub fn 名前(&self) -> &トラックの名前 {
        &self.名前
    }

    /// トラックが動かす種類の名前。無ければ、トラックは種類を指定しない。
    pub fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }

    /// トラックの箱の並び。
    pub fn 箱list(&self) -> &[箱] {
        &self.箱list
    }

    /// トラックの印の並び。
    pub fn 印list(&self) -> &[印] {
        &self.印list
    }
}

/// 箱を始まりの順に並べたとき、隣り合う箱が重ならない(前の箱の終わりが次の箱の始まり以前)ことを確かめる。
fn check箱が重ならない(箱list: &[箱]) -> Result<(), トラックの生成Error> {
    let mut 始まりの順: Vec<usize> = (0..箱list.len()).collect();
    始まりの順.sort_by_key(|位置| 箱list[*位置].区間().始まり());
    for 隣り合う2つ in 始まりの順.windows(2) {
        let &[先, 後] = 隣り合う2つ else {
            continue;
        };
        if 箱list[先].区間().終わり() > 箱list[後].区間().始まり() {
            return Err(トラックの生成Error::箱が重なる {
                先の箱: 箱の番号::from位置(先),
                後の箱: 箱の番号::from位置(後),
            });
        }
    }
    Ok(())
}

/// トラックの生成Errorとは、渡した箱の並びと印の並びがトラックとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum トラックの生成Error {
    /// 同じトラックの2つの箱が重なっている。
    #[error("同じトラックの箱{先の箱:?}と箱{後の箱:?}が重なっている")]
    箱が重なる {
        /// 重なった2つの箱のうち、始まりが前の箱。
        先の箱: 箱の番号,
        /// 重なった2つの箱のうち、始まりが後の箱。
        後の箱: 箱の番号,
    },
}

impl M不変Data for トラックの生成Error {}
impl MValueObject for トラックの生成Error {}
