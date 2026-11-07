//! 1ファイルを行順に走査し、波括弧の深さを追いながら型定義とimplブロックの観測を集める。
//! 深さ0で始まる宣言だけを対象とするため、関数やimplの内側に入れ子で定義された型は数えない。

use super::observation::観測;
use super::本体kinddef::本体Kind;
use super::{定義の行, 実装の行};

enum 走査状態 {
    外側,
    本体 { 種別: 本体Kind, 宣言の文字列: String, 件数: usize },
}

pub fn 走査する(内容: &str) -> Vec<観測> {
    let mut 観測list = Vec::new();
    let mut 状態 = 走査状態::外側;
    let mut 深さ: usize = 0;
    for 行 in 内容.lines() {
        let 行前の深さ = 深さ;
        深さ = 次の深さ(深さ, 行);
        状態 = 一行を処理する(状態, 行, 行前の深さ, 深さ, &mut 観測list);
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

fn 一行を処理する(状態: 走査状態, 行: &str, 行前の深さ: usize, 行後の深さ: usize, 観測list: &mut Vec<観測>) -> 走査状態 {
    let 走査状態::本体 { 種別, 宣言の文字列, 件数 } = 状態 else {
        return 宣言の開始を判定する(行, 行前の深さ, 行後の深さ, 観測list);
    };
    let 次の件数 = 件数 + usize::from(行前の深さ == 1 && 種別.数える対象か(行));
    if 行後の深さ == 0 {
        観測list.push(種別.to観測(宣言の文字列, 次の件数));
        return 走査状態::外側;
    }
    走査状態::本体 {
        種別, 宣言の文字列, 件数: 次の件数
    }
}

fn 宣言の開始を判定する(行: &str, 行前の深さ: usize, 行後の深さ: usize, 観測list: &mut Vec<観測>) -> 走査状態 {
    if 行前の深さ != 0 {
        return 走査状態::外側;
    }
    let 宣言 = 定義の行::宣言の種別と型名を読み取る(行).or_else(|| 実装の行::実装対象の経路の文字列(行).map(|文字列| (本体Kind::実装(実装の行::実装kindを読み取る(行)), 文字列)));
    let Some((種別, 宣言の文字列)) = 宣言 else {
        return 走査状態::外側;
    };
    if 行後の深さ == 0 {
        観測list.push(種別.to観測(宣言の文字列, 0));
        return 走査状態::外側;
    }
    走査状態::本体 { 種別, 宣言の文字列, 件数: 0 }
}
