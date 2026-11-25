//! 材質の一覧: モデルが持つ材質を、材質の識別子から材質への表で持つ値。次に発行する材質の識別子も持つ。`Arc` で共有して読む。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;

use super::{材質, 材質の識別子};
use crate::画像の識別子;

/// 材質の一覧とは、モデル全体の値の1つであり、材質の識別子から材質への表と、次に発行する材質の識別子の組のことである。層の積み重ねの外に持ち、どの層の計算にも入らない。
/// モデルのファイルと表示は `Arc` で共有して読み、変えるときは新しい一覧を作る。表示は `Arc` が同じかで材質の変化を見分ける。新しいモデル(`Default`)の一覧は空である。
#[derive(Debug, PartialEq, Default)]
pub struct 材質の一覧 {
    材質map: BTreeMap<材質の識別子, 材質>,
    次に発行する識別子: 材質の識別子,
}

impl M共有される不変Data for 材質の一覧 {}

impl 材質の一覧 {
    /// 識別子の材質。無ければ None を返す。
    pub fn find材質(&self, 材質: 材質の識別子) -> Option<&材質> {
        self.材質map.get(&材質)
    }

    /// 材質を識別子の順に並べる。
    pub fn iter材質(&self) -> impl Iterator<Item = (材質の識別子, &材質)> {
        self.材質map.iter().map(|(識別子, 材質)| (*識別子, 材質))
    }

    /// 次に足す材質の識別子。足す材質を、コマンドの中身に持たせるために読む。
    pub fn 次に発行する識別子(&self) -> 材質の識別子 {
        self.次に発行する識別子
    }

    /// 画像を基本色の画像として参照している材質のうち、識別子の一番小さいもの。どれも参照していなければ None を返す。参照中の画像を消すコマンドを断るときに使う。
    pub fn find画像を参照する材質(&self, 画像: 画像の識別子) -> Option<材質の識別子> {
        self.材質map.iter().find(|(_, 材質)| 材質.基本色の画像() == Some(画像)).map(|(識別子, _)| *識別子)
    }

    // 材質を足し、次に発行する識別子を進めた一覧。前提: 識別子は次に発行する識別子であり、確認を通っている。
    #[must_use]
    pub(crate) fn with材質を足した(&self, 識別子: 材質の識別子, 値: 材質) -> Self {
        let mut 材質map = self.材質map.clone();
        材質map.insert(識別子, 値);
        Self {
            材質map,
            次に発行する識別子: 識別子.calc次の識別子(),
        }
    }

    // 識別子の材質を置き換えた一覧。前提: 識別子の材質がある。
    #[must_use]
    pub(crate) fn with材質を変えた(&self, 識別子: 材質の識別子, 値: 材質) -> Self {
        let mut 材質map = self.材質map.clone();
        材質map.insert(識別子, 値);
        Self {
            材質map,
            次に発行する識別子: self.次に発行する識別子,
        }
    }

    // 識別子の材質を消した一覧。消した識別子は使い回さないので、次に発行する識別子は変えない。
    #[must_use]
    pub(crate) fn with材質を消した(&self, 識別子: 材質の識別子) -> Self {
        let mut 材質map = self.材質map.clone();
        材質map.remove(&識別子);
        Self {
            材質map,
            次に発行する識別子: self.次に発行する識別子,
        }
    }
}
