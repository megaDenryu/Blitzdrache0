//! `#[cfg(test)]`の付いた項目が占める行の範囲を求める工程。受け取るのは原文、返すのは範囲の並びを持つ値(`テストの項目の範囲List`)である。
//!
//! 範囲を作るのは、波括弧の外(深さ0)に在る項目に付いた属性だけである。構造体のフィールドや列挙の選択肢に付いた属性は、次の `;` か波括弧の対応までを範囲とすると、
//! 後ろに並ぶ本番の項目まで範囲へ飲み込んでしまうため、範囲にしない。
//!
//! 属性が付くのは次の1項目だけであり、ファイルの末尾までではない。`#[cfg(test)] mod tests;`のように
//! 1行で閉じる宣言もあれば、`#[cfg(test)] mod tests { ... }`のように波括弧で閉じる項目もある。
//! ファイルの途中で打ち切ると、その下に並ぶ本番のリテラルが検査から丸ごと落ちる。
//!
//! 数えるのはコードだけの行である。コメントの中の`#[cfg(test)]`や、文字列の中の波括弧を数えないためである。
//!
//! ファイル名のリテラルの重複の検査と、型の分量の観測が、同じこの範囲を使う。テストの項目の見分けを2か所に書かないためである。

use std::ops::RangeInclusive;

use crate::conform::原文の字句解析::コードだけの行一覧;

const テストの属性: &str = "#[cfg(test)]";

/// テストの項目の範囲Listとは、1つの原文の、深さ0の `#[cfg(test)]` の付いた項目が占める行の範囲(両端を含む)を、行の昇順に並べた値のことである。
pub(crate) struct テストの項目の範囲List {
    範囲list: Vec<RangeInclusive<usize>>,
}

impl テストの項目の範囲List {
    /// 原文に属性が1つも無ければ、字句の走査をせずに空を返す。
    pub(crate) fn from原文(内容: &str) -> Self {
        if !内容.contains(テストの属性) {
            return Self { 範囲list: Vec::new() };
        }
        let mut 探索状態 = 範囲の探索状態::new();
        for (添字, 行) in コードだけの行一覧(内容).iter().enumerate() {
            探索状態.step行(添字 + 1, 行);
        }
        Self { 範囲list: 探索状態.範囲list }
    }

    /// 行がどれかの範囲の中に在るか。
    pub(crate) fn 行が範囲の中か(&self, 行番号: usize) -> bool {
        self.範囲list.iter().any(|範囲| 範囲.contains(&行番号))
    }

    /// 行番号の行から始まるテストの項目があれば、項目の最後の行。
    pub(crate) fn find行番号から始まる項目の終わりの行(&self, 行番号: usize) -> Option<usize> {
        self.範囲list.iter().find(|範囲| *範囲.start() == 行番号).map(|範囲| *範囲.end())
    }
}

/// 属性の行から項目の終わりを探す状態。波括弧が1度でも開いたらその対応が閉じた行で終わり、
/// 開かないまま文が閉じたらその行で終わる。
struct 範囲の探索状態 {
    深さ: usize,
    属性の行: Option<usize>, // 項目の終わりを探している間の、属性の行
    波括弧を開いた: bool,    // 探している項目が、波括弧を1度でも開いたか
    範囲list: Vec<RangeInclusive<usize>>,
}

impl 範囲の探索状態 {
    fn new() -> Self {
        Self {
            深さ: 0,
            属性の行: None,
            波括弧を開いた: false,
            範囲list: Vec::new(),
        }
    }

    fn step行(&mut self, 行番号: usize, 行: &str) {
        if self.属性の行.is_none() && self.深さ == 0 && 行.contains(テストの属性) {
            self.属性の行 = Some(行番号);
            self.波括弧を開いた = false;
        }
        for 文字 in 行.chars() {
            match 文字 {
                '{' => {
                    self.深さ += 1;
                    self.波括弧を開いた = true;
                }
                '}' => {
                    self.深さ = self.深さ.saturating_sub(1);
                    if self.深さ == 0 && self.波括弧を開いた {
                        self.項目を閉じる(行番号);
                    }
                }
                ';' if !self.波括弧を開いた => self.項目を閉じる(行番号),
                _ => {}
            }
        }
    }

    fn 項目を閉じる(&mut self, 終わりの行: usize) {
        if let Some(始まりの行) = self.属性の行.take() {
            self.範囲list.push(始まりの行..=終わりの行);
        }
    }
}
