//! @explain 範囲の探索状態: コードだけの行を順に読み、`#[cfg(test)]` の付いた項目の終わりを探す状態。受け取るのはコードだけの行、返すのは項目の範囲の並びである。
//! 終わりの決め方は親の `テストの項目の範囲` の冒頭にある。

use std::ops::RangeInclusive;

use super::テストの属性;

/// @explain 1つのテストの項目が占める行の範囲(両端を含む)と、属性を書いた所の波括弧の深さ。
pub(super) struct テストの項目の範囲 {
    pub(super) 行の範囲: RangeInclusive<usize>,
    pub(super) 属性の波括弧の深さ: usize,
}

/// @explain 行を読み進めながら、波括弧の深さと、丸括弧と角括弧を合わせた深さを追い、終わりを探している項目を1つまで持つ状態。
#[derive(Default)]
pub(super) struct 範囲の探索状態 {
    波括弧の深さ: usize,
    括弧の深さ: usize,
    探している項目: Option<探している項目>,
    範囲list: Vec<テストの項目の範囲>,
}

/// @explain 属性を見た行と、そのときの2つの深さと、項目が波括弧を1度でも開いたかと、項目が関数か(`fn` の語を読んだか)。
struct 探している項目 {
    属性の行: usize,
    属性の波括弧の深さ: usize,
    属性の括弧の深さ: usize,
    波括弧を開いたか: bool,
    関数か: bool,
}

impl 範囲の探索状態 {
    pub(super) fn 行を読む(&mut self, 行番号: usize, 行: &str) {
        if self.探している項目.is_none() && 行.contains(テストの属性) {
            self.探している項目 = Some(探している項目 {
                属性の行: 行番号,
                属性の波括弧の深さ: self.波括弧の深さ,
                属性の括弧の深さ: self.括弧の深さ,
                波括弧を開いたか: false,
                関数か: false,
            });
        }
        if let Some(項目) = &mut self.探している項目 {
            項目.関数か |= 行.split(|文字: char| !文字.is_alphanumeric() && 文字 != '_').any(|語| 語 == "fn");
        }
        for 文字 in 行.chars() {
            if self.文字を読み項目が終わったか(文字) {
                self.項目を閉じる(行番号);
            }
        }
    }

    pub(super) fn into範囲list(self) -> Vec<テストの項目の範囲> {
        self.範囲list
    }

    // @explain 1文字ぶん2つの深さを進め、探している項目がこの文字で終わったかを答える。
    fn 文字を読み項目が終わったか(&mut self, 文字: char) -> bool {
        match 文字 {
            '{' => self.波括弧の深さ += 1,
            '}' => self.波括弧の深さ = self.波括弧の深さ.saturating_sub(1),
            '(' | '[' => self.括弧の深さ += 1,
            ')' | ']' => self.括弧の深さ = self.括弧の深さ.saturating_sub(1),
            _ => {}
        }
        let Some(項目) = &mut self.探している項目 else {
            return false;
        };
        if 文字 == '{' {
            項目.波括弧を開いたか = true;
        }
        項目.この文字で終わるか(文字, self.波括弧の深さ, self.括弧の深さ)
    }

    fn 項目を閉じる(&mut self, 終わりの行: usize) {
        if let Some(項目) = self.探している項目.take() {
            self.範囲list.push(テストの項目の範囲 {
                行の範囲: 項目.属性の行..=終わりの行,
                属性の波括弧の深さ: 項目.属性の波括弧の深さ,
            });
        }
    }
}

impl 探している項目 {
    // @contract 2つの深さは、この文字を読んだ後の値である。
    fn この文字で終わるか(&self, 文字: char, 波括弧の深さ: usize, 括弧の深さ: usize) -> bool {
        if self.波括弧を開いたか {
            return 文字 == '}' && 波括弧の深さ == self.属性の波括弧の深さ;
        }
        match 文字 {
            '}' => 波括弧の深さ < self.属性の波括弧の深さ,
            ')' | ']' => 括弧の深さ < self.属性の括弧の深さ,
            ';' => 括弧の深さ == self.属性の括弧の深さ,
            ',' => !self.関数か && self.属性の波括弧の深さ > 0 && 括弧の深さ == self.属性の括弧の深さ,
            _ => false,
        }
    }
}
