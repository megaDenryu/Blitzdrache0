//! @explain @purpose @contract @see 植生定義の正本。エディターのチャンクソースが運ぶ植生定義IDから、焼く実体と個体の大きさの範囲を引く。
//!
//! エディターへ配る版付きカタログを持たないのは、段Fの裁定で編集画面が植生の種類を選ばず針葉樹1種に固定であり、
//! 参照: `_doc/計画/エディターからゲームまでの統合の作戦.md`「段F」

#[path = "植生定義の正本def/植生定義の識別子.rs"]
mod 植生定義の識別子;

pub use 植生定義の識別子::植生定義ID;

use super::archetype_identity::原型の識別;
use crate::大きさの範囲;

#[derive(Clone, Copy)]
pub(crate) struct 植生定義の正本 {
    pub 識別子: &'static str,
    pub 表示名: &'static str,
    pub 原型: 原型の識別,
    pub 大きさの範囲: 大きさの範囲,
}

const 針葉樹の原型: 原型の識別 = 原型の識別::new("editor_conifer", crate::宣言したソース::小物(crate::小物のソース::針葉樹));

/// @purpose 針葉樹を同じ背丈だけで並べず、若木から成木までを混ぜる。
const 針葉樹の大きさの範囲: 大きさの範囲 = 大きさの範囲 { 下限: 0.8, 上限: 1.6 };

pub(crate) fn 全植生定義() -> [植生定義の正本; 1] {
    [植生定義の正本 {
        識別子: "conifer",
        表示名: "針葉樹",
        原型: 針葉樹の原型,
        大きさの範囲: 針葉樹の大きさの範囲,
    }]
}

pub(crate) fn 識別子から植生定義を参照する(識別子: &植生定義ID) -> Option<植生定義の正本> {
    全植生定義().into_iter().find(|定義| 定義.識別子 == 識別子.文字列())
}

/// @explain @contract 植生定義の正本が読む原型の識別。世界のアセット定義の一覧がこれをそのまま登録する。
pub(crate) fn 全植生の原型識別一覧() -> Vec<原型の識別> {
    let mut 一覧: Vec<原型の識別> = Vec::new();
    for 定義 in 全植生定義() {
        if !一覧.contains(&定義.原型) {
            一覧.push(定義.原型);
        }
    }
    一覧
}
