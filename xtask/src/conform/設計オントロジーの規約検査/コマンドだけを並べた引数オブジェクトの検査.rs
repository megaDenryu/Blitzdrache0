//! @purpose @contract 走査したソース群の中の、`MParameter` を名乗る構造体のフィールドがどれも `MCommand` を名乗る型であれば違反にする検査。
//! `MCommand` だけを名前付きのフィールドに並べた構造体は、定義により `MCommandTuple` であり、状態遷移の役割のコマンドの位置へ入れる命令である(設計オントロジー第2節・2.6節)。
//! `MParameter` はコマンドの位置へ入れない必須入力の組であるため、この形の型が `MParameter` を名乗るのは取り違えである。
//! 2026-09-28 に、Esca の `経路の開閉と旅行者の歩行の更新Commands` がこの形のまま `MParameter` を名乗り、実際にこの取り違えが起きたため、形を機械で捕まえる。
//! `MCommandTuple` も名乗る型は、排他の検査(`分類の排他と網羅の検査.rs`)が報告するため、ここでは報告しない。フィールドを読めない型と、フィールドを持たない型は、コマンドだけを並べた形と確かめられないため違反にしない。

use std::collections::HashSet;

use super::super::violation::違反;
use super::型の同一性def::型の同一性;
use super::構造体のフィールドの読み取り::構造体のフィールドの読み手;
use super::設計解釈マーカーの一覧::設計解釈マーカー;
use super::走査したソース群def::走査したソース群;

const コマンドだけを並べた違反: &str =
    "のフィールドはどれも `MCommand` を名乗る型である。`MCommand` だけを名前付きのフィールドに並べた構造体は状態遷移の役割のコマンドの位置へ入れる命令の組であり、`MParameter` でなく `MStateMachineCommandInput` と `MCommandTuple` を名乗る";

/// @contract `MParameter` を名乗る構造体のフィールドが、どれも `MCommand` を名乗る型でないこと。
pub(super) fn findコマンドだけを並べた引数オブジェクトの違反(ソース群: &走査したソース群) -> Vec<違反> {
    let 命令の組の同一性set: HashSet<型の同一性> = ソース群.設計解釈マーカーの実装list(設計解釈マーカー::MCommandTuple).iter().map(|型| ソース群.型の同一性(型)).collect();
    let 読み手 = 構造体のフィールドの読み手::new(ソース群);
    ソース群
        .設計解釈マーカーの実装list(設計解釈マーカー::MParameter)
        .iter()
        .filter(|型| !命令の組の同一性set.contains(&ソース群.型の同一性(型)))
        .filter(|型| 読み手.構造体のフィールドを読む(型).どのフィールドもコマンドか())
        .map(|型| 型.to違反(コマンドだけを並べた違反.to_string()))
        .collect()
}
