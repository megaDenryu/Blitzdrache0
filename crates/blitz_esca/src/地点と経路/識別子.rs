//! @explain @purpose @contract @coupled 地点の識別子と経路の識別子。地図(`地点と経路のグラフ`)が、その地点・経路が自分の中に在ることを確認してから渡す値である。
//! Graphiteが生成する識別子(`地点Id`・`経路Id`)は中身の文字列が公開されており、誰でも任意の文字列から作れる。それをそのまま状態や命令へ入れると、
//! 地図に無い地点・経路を指す値が型の上で作れてしまう。そのためこのモジュールの外では作れない型で包む。
//! コンストラクタの可視性は `pub(super)` であり、`地点と経路` の子のモジュール全部へ開いている。Rustの可視性は地図だけへ絞れない(地図とこのモジュールは兄弟である)ため、
//! 呼ぶ側を次の3つに限ることを規約として守る。地図(自分の中を検索して見つけた図式の識別子を包む)と、開閉の規則(地図が並べた経路の図式の識別子を包む)と、
//! 地図の確認(`地図の確認.rs`。確認中のグラフが並べた地点と経路の図式の識別子を包む)である。
//! どれも、地図か確認中のグラフが自分の中から取り出した図式の識別子だけを包み、外から受け取った図式の識別子を包まない。
//! 別の地図が渡した識別子は型の上では区別できないため、状態遷移はその識別子が規則の地図に在ることを改めて確認する。
//! 2つの識別子は、集合の要素とマップのキーとして順序が決まる必要があるため、中身の文字列の順で全順序を持つ。

use std::cmp::Ordering;

use blitz_design::{MValueObject, M不変Data};

use super::図式::地点と経路の図式::{地点Id, 経路Id};

/// @explain 地図が在ることを確認した地点を指す識別子。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 地点の識別子(地点Id);

impl M不変Data for 地点の識別子 {}
impl MValueObject for 地点の識別子 {}

impl 地点の識別子 {
    /// @explain @contract 地図が自分の中から取り出した図式の識別子を包む。呼ぶのは地図だけである。
    pub(super) fn from確認した図式の識別子(識別子: 地点Id) -> Self {
        Self(識別子)
    }

    /// @explain @contract 包んでいる図式の識別子。地図が自分の中を検索するときにだけ使う。
    pub(super) fn 図式の識別子(&self) -> &地点Id {
        &self.0
    }

    pub fn 表記(&self) -> &str {
        &self.0.0
    }
}

impl PartialOrd for 地点の識別子 {
    fn partial_cmp(&self, 右辺: &Self) -> Option<Ordering> {
        Some(self.cmp(右辺))
    }
}

impl Ord for 地点の識別子 {
    /// @explain @contract 中身の文字列の順。等しさ(導出した `Eq`)も中身の文字列の一致であるため、2つは食い違わない。
    fn cmp(&self, 右辺: &Self) -> Ordering {
        self.表記().cmp(右辺.表記())
    }
}

/// @explain 地図が在ることを確認した経路を指す識別子。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 経路の識別子(経路Id);

impl M不変Data for 経路の識別子 {}
impl MValueObject for 経路の識別子 {}

impl 経路の識別子 {
    /// @explain @contract @see 地図が自分の中から取り出した図式の識別子を包む。呼ぶのは地図と開閉の規則だけである(モジュールの冒頭を見る)。
    pub(super) fn from確認した図式の識別子(識別子: 経路Id) -> Self {
        Self(識別子)
    }

    /// @explain @contract 包んでいる図式の識別子。地図が自分の中を検索するときにだけ使う。
    pub(super) fn 図式の識別子(&self) -> &経路Id {
        &self.0
    }

    pub fn 表記(&self) -> &str {
        &self.0.0
    }
}

impl PartialOrd for 経路の識別子 {
    fn partial_cmp(&self, 右辺: &Self) -> Option<Ordering> {
        Some(self.cmp(右辺))
    }
}

impl Ord for 経路の識別子 {
    /// @explain @contract 中身の文字列の順。等しさ(導出した `Eq`)も中身の文字列の一致であるため、2つは食い違わない。
    fn cmp(&self, 右辺: &Self) -> Ordering {
        self.表記().cmp(右辺.表記())
    }
}
