//! @explain @contract タイムラインのトラック。クリップとシグナルを横に並べる行であり、同じトラックのクリップどうしが重ならないことをこの型の構築が保証する。

use blitz_design::{MValueObject, M不変Data};

use crate::{クリップ, クリップの番号, シグナル, トラックの名前, 種類の名前};

/// @explain @contract @purpose トラックとは、名前と、動かす種類の名前(無くてよい)と、クリップの列と、シグナルの列を持つ行のことである。
/// クリップどうしは重ならない。シグナルはクリップと重なってよく、シグナルどうしは同じ時刻にあってよい。トラックが動かす物は持たない。1つのタイムラインを複数の場面で使い回すため、結び付け先は使う側の場面が持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct トラック {
    名前: トラックの名前,
    種類: Option<種類の名前>,
    クリップlist: Vec<クリップ>,
    シグナルlist: Vec<シグナル>,
}

impl M不変Data for トラック {}
impl MValueObject for トラック {}

impl トラック {
    /// @explain @contract 名前と種類の名前とクリップの列とシグナルの列から、トラックを作る。クリップどうしが重なっていれば失敗する。クリップとシグナルの並び順は保つ。
    pub fn try_from名前と種類とクリップとシグナル(名前: トラックの名前, 種類: Option<種類の名前>, クリップlist: Vec<クリップ>, シグナルlist: Vec<シグナル>) -> Result<Self, トラックの生成Error> {
        checkクリップが重ならない(&クリップlist)?;
        Ok(Self {
            名前, 種類, クリップlist, シグナルlist
        })
    }

    pub fn 名前(&self) -> &トラックの名前 {
        &self.名前
    }

    /// @explain トラックが動かす種類の名前。無ければ、トラックは種類を指定しない。
    pub fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }

    pub fn クリップlist(&self) -> &[クリップ] {
        &self.クリップlist
    }

    pub fn シグナルlist(&self) -> &[シグナル] {
        &self.シグナルlist
    }
}

/// @explain クリップを始まりの順に並べたとき、隣り合うクリップが重ならない(前のクリップの終わりが次のクリップの始まり以前)ことを確認する。
fn checkクリップが重ならない(クリップlist: &[クリップ]) -> Result<(), トラックの生成Error> {
    let mut 始まりの順: Vec<usize> = (0..クリップlist.len()).collect();
    始まりの順.sort_by_key(|位置| クリップlist[*位置].区間().始まり());
    for 隣り合う2つ in 始まりの順.windows(2) {
        let &[先, 後] = 隣り合う2つ else {
            continue;
        };
        if クリップlist[先].区間().終わり() > クリップlist[後].区間().始まり() {
            return Err(トラックの生成Error::クリップが重なる {
                先のクリップ: クリップの番号::from位置(先),
                後のクリップ: クリップの番号::from位置(後),
            });
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum トラックの生成Error {
    #[error("同じトラックのクリップ{先のクリップ:?}とクリップ{後のクリップ:?}が重なっている")]
    クリップが重なる {
        先のクリップ: クリップの番号,
        後のクリップ: クリップの番号,
    },
}

impl M不変Data for トラックの生成Error {}
impl MValueObject for トラックの生成Error {}
