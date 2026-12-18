//! @explain @coupled 1ファイルを行順に走査し、波括弧の深さを追いながら型定義とimplブロックの観測を集める。
//! 深さ0で始まる宣言だけを対象とするため、関数やimplの内側に入れ子で定義された型は数えない。
//! 深さ0で `#[cfg(test)]` を付けた項目(型・impl・`mod`)は、テストのコードであり数えない。属性の範囲の求め方はconformの `テストの項目の範囲` を借りる。
//! 読み飛ばすのは、範囲のうち深さ0の項目に付いた属性から作ったものだけである。構造体のフィールドや列挙の選択肢、impl の中のメソッドに付けた属性の範囲は読み飛ばさず、その型は数える。

use super::observation::観測;
use super::本体kind::本体Kind;
use super::{定義の行, 実装の行};
use crate::conform::テストの項目の範囲::テストの項目の範囲List;

enum 走査状態Kind {
    外側,
    本体 { 種別: 本体Kind, 宣言の文字列: String, 件数: usize },
}

pub fn 走査する(内容: &str) -> Vec<観測> {
    let テストの項目の範囲list = テストの項目の範囲List::from原文(内容);
    let mut 観測list = Vec::new();
    let mut 状態 = 走査状態Kind::外側;
    let mut 深さ: usize = 0;
    let mut 読み飛ばすテストの項目の終わりの行: Option<usize> = None;
    for (添字, 行) in 内容.lines().enumerate() {
        let 行番号 = 添字 + 1;
        let 行前の深さ = 深さ;
        深さ = 次の深さ(深さ, 行);
        if 読み飛ばすテストの項目の終わりの行.is_none() {
            読み飛ばすテストの項目の終わりの行 = テストの項目の範囲list.find行番号から始まる波括弧の外の項目の終わりの行(行番号);
        }
        if let Some(終わりの行) = 読み飛ばすテストの項目の終わりの行 {
            読み飛ばすテストの項目の終わりの行 = (行番号 < 終わりの行).then_some(終わりの行);
            continue;
        }
        状態 = step走査状態(状態, 行, 行前の深さ, 深さ, &mut 観測list);
    }
    観測list
}

fn 次の深さ(現在: usize, 行: &str) -> usize {
    行.chars().fold(現在, |深さ, 文字| match 文字 {
        '{' => 深さ + 1,
        '}' => 深さ.saturating_sub(1),
        _ => 深さ,
    })
}

fn step走査状態(状態: 走査状態Kind, 行: &str, 行前の深さ: usize, 行後の深さ: usize, 観測list: &mut Vec<観測>) -> 走査状態Kind {
    let 走査状態Kind::本体 { 種別, 宣言の文字列, 件数 } = 状態 else {
        return 宣言の開始を判定する(行, 行前の深さ, 行後の深さ, 観測list);
    };
    let 次の件数 = 件数 + usize::from(行前の深さ == 1 && 種別.数える対象か(行));
    if 行後の深さ == 0 {
        観測list.push(種別.to観測(宣言の文字列, 次の件数));
        return 走査状態Kind::外側;
    }
    走査状態Kind::本体 {
        種別, 宣言の文字列, 件数: 次の件数
    }
}

fn 宣言の開始を判定する(行: &str, 行前の深さ: usize, 行後の深さ: usize, 観測list: &mut Vec<観測>) -> 走査状態Kind {
    if 行前の深さ != 0 {
        return 走査状態Kind::外側;
    }
    let 宣言 = 定義の行::宣言の種別と型名を読み取る(行).or_else(|| 実装の行::実装対象の経路の文字列(行).map(|文字列| (本体Kind::実装(実装の行::実装kindを読み取る(行)), 文字列)));
    let Some((種別, 宣言の文字列)) = 宣言 else {
        return 走査状態Kind::外側;
    };
    if 行後の深さ == 0 {
        観測list.push(種別.to観測(宣言の文字列, 0));
        return 走査状態Kind::外側;
    }
    走査状態Kind::本体 { 種別, 宣言の文字列, 件数: 0 }
}
