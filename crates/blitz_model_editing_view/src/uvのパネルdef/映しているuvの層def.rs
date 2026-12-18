//! @explain @contract @purpose @see 映しているUVの層: パネルが映しているファイルの、選んだ UV の層の計算の結果のメッシュと、その層が置いた UV の列を借りた値。欄へ描く図形と、面の角を拾って選ぶ計算(`面の角を拾えるUVの層`)と、選んだ面の角を仮に動かして見せる計算(子のモジュール `面の角の動かし方`)が、このメッシュと UV を読む。
//! 表示と選択の計算は、控えが所有する層の結果を借りる。
//! 読む UV は、その層が置いた UV(`映しているファイル::find_uvの層が置いたuv`)である。UV の層の状態が当て先の全部を失ったか大きさが上限を超えたときは、層が入力をそのまま渡していて、結果の UV は下の層のものなので読まない(この値は作れない)。見せる UV と、UV を動かすコマンドが土台にする UV を揃えるためである(`_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5)。
//! 面の角を拾う半径は持たない。半径を使って拾う計算は `面の角を拾えるUVの層` が持ち、この値には、描画が使う読み取りメソッドと、半径を使わない変換メソッドだけを置く。

#[path = "映しているuvの層def/面の角の動かし方.rs"]
mod 面の角の動かし方;

use std::collections::BTreeSet;

use blitz_model_editing_core::{calc_uvのつながりの島list, 位相つきのメッシュ, 面の角のUV, 面の角の番号, 面の角の識別子};

use super::uvの線分def::UVの線分;
use super::uvを置いた面の角def::UVを置いた面の角;

/// @proof 映しているUVの層とは、パネルが映しているファイルの、選んだ UV の層までを適用して計算した結果のメッシュと、その層が置いた面の角の UV の列(面の角の並び順。ドラッグのあいだは仮に動かした列)の組のことである。
pub(crate) struct 映しているUVの層<'開いているファイルの管理> {
    メッシュ: &'開いているファイルの管理 位相つきのメッシュ,
    uvlist: &'開いているファイルの管理 [面の角のUV],
}

impl<'開いているファイルの管理> 映しているUVの層<'開いているファイルの管理> {
    /// @explain メッシュと、そのメッシュの面の角と同じ長さの UV の列を借りて作る。
    pub(super) fn fromメッシュとuvlist(メッシュ: &'開いているファイルの管理 位相つきのメッシュ, uvlist: &'開いているファイルの管理 [面の角のUV]) -> Self {
        Self { メッシュ, uvlist }
    }

    /// @explain 面の角の数。UV の列の長さである。未設定の面の角も数える。描く図形の数の見込みに使う。
    pub(crate) fn 面の角の数(&self) -> usize {
        self.uvlist.len()
    }

    /// @explain UV を置いた面の角を、面の角の並び順に取り出す。未設定の面の角は飛ばす。
    pub(crate) fn iter_uvを置いた面の角(&self) -> impl Iterator<Item = UVを置いた面の角> + '_ {
        self.メッシュ.面の角list().iter面の角().filter_map(|(面の角, _, 頂点)| match self.uvlist[面の角.添字()] {
            面の角のUV::置いた(位置) => Some(UVを置いた面の角::new(面の角, 頂点, 位置)),
            面の角のUV::未設定 => None,
        })
    }

    /// @explain 面ごとの、面の角の番号と UV の組の列。面の並び順に、各面の角の並び順で並べる。
    pub(crate) fn calc面ごとの角list(&self) -> Vec<Vec<(面の角の番号, 面の角のUV)>> {
        self.メッシュ
            .面の角list()
            .iter面ごとの面の角の番号()
            .map(|角の番号list| 角の番号list.map(|面の角| (面の角, self.uvlist[面の角.添字()])).collect())
            .collect()
    }

    /// @explain UV を置いた面の角のうち、選んだ面の角の識別子の集合に入っているものを、面の角の並び順に取り出す。メッシュの全部の面の角の識別子は作らない。
    pub(crate) fn iter選んだ面の角<'選択>(&'選択 self, 選んだ面の角set: &BTreeSet<面の角の識別子>) -> impl Iterator<Item = UVを置いた面の角> + '選択 {
        let 選んだ番号set = self.メッシュ.面の角list().to面の角の番号set(選んだ面の角set);
        self.iter_uvを置いた面の角().filter(move |角| 選んだ番号set.contains(&角.面の角()))
    }

    /// @explain 面の隣り合う2つの面の角がどちらも UV を置いた面の角のとき、その2つの UV の位置を結ぶ線分を、面の並び順に、面の中の角の並び順で取り出す。面の最後の角は、面の最初の角と組にする。
    pub(crate) fn iter面の線分(&self) -> impl Iterator<Item = UVの線分> + '_ {
        self.メッシュ.面の角list().iter面ごとの面の角の番号().flat_map(move |角の番号list| {
            let 次の角の番号list = 角の番号list.clone().cycle().skip(1);
            角の番号list.zip(次の角の番号list).filter_map(move |(今, 次)| match (self.uvlist[今.添字()], self.uvlist[次.添字()]) {
                (面の角のUV::置いた(始点), 面の角のUV::置いた(終点)) => Some(UVの線分::new(始点, 終点)),
                _ => None,
            })
        })
    }

    /// @explain 面の角の識別子の集合のうち、このメッシュにある面の角の番号の集合。
    pub(crate) fn to面の角の番号set(&self, 識別子set: &BTreeSet<面の角の識別子>) -> BTreeSet<面の角の番号> {
        self.メッシュ.面の角list().to面の角の番号set(識別子set)
    }

    pub(crate) fn to面の角の識別子set(&self, 番号set: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の識別子> {
        self.メッシュ.面の角list().to面の角の識別子set(番号set)
    }

    /// @explain メッシュの面の角を、UV のつながりの島ごとに分けた列。
    pub(crate) fn calc島list(&self) -> Vec<Vec<面の角の番号>> {
        calc_uvのつながりの島list(self.メッシュ)
    }
}
