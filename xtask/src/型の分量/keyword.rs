//! @explain @purpose 宣言行の先頭に付く可視性・実行様式の修飾子を取り除く。型名とメソッドの判定を
//! 修飾子の有無から独立させるために、行頭の正規化だけをここに閉じている。
//!
//! 可視性は`pub(in crate::app)`のように括弧の中へ経路を書けるため、文字列の一覧では数え上げられない。
//! `pub`に続く括弧は、対応する閉じ括弧までを1つの修飾子として飛ばす。可視性の文法に括弧の入れ子は現れない。

const 実行様式の修飾子一覧: [&str; 3] = ["unsafe", "async", "const"];

pub fn 修飾子を取り除く(行: &str) -> &str {
    let mut 残り = 行.trim_start();
    loop {
        match 可視性を剥がす(残り).or_else(|| 実行様式を剥がす(残り)) {
            Some(次) => 残り = 次.trim_start(),
            None => return 残り,
        }
    }
}

/// @explain `pub`と、それに続く`(crate)`・`(super)`・`(in crate::app)`のような公開範囲の指定をまとめて剥がす。
fn 可視性を剥がす(残り: &str) -> Option<&str> {
    let 後ろ = 残り.strip_prefix("pub")?;
    let Some(括弧の中) = 後ろ.strip_prefix('(') else {
        return 空白が続くか(後ろ);
    };
    let 閉じ位置 = 括弧の中.find(')')?;
    空白が続くか(括弧の中.get(閉じ位置 + 1..)?)
}

fn 実行様式を剥がす(残り: &str) -> Option<&str> {
    実行様式の修飾子一覧.iter().find_map(|修飾子| 残り.strip_prefix(*修飾子).and_then(空白が続くか))
}

/// @purpose 修飾子の文字列で始まるだけの識別子(`publish`・`constant`等)を剥がさないための境界判定。
fn 空白が続くか(後ろ: &str) -> Option<&str> {
    後ろ.starts_with(char::is_whitespace).then_some(後ろ)
}
