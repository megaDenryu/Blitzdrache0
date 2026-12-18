//! @explain @purpose @coupled Graphiteの生成物とテストのコードを除いたファイルごとの観測と、除いた生成物とテストのファイルのList。受け取るのは走査した原文のList、返すのは観測のListと、除いた生成物のパスのListと、除いたテストのファイルのパスのListである。
//!
//! 計測は手で書いた型への責務の集中を見るものであり、Graphiteの生成物が利用者の型へ足すimplは手で編集できず、その目的に当たらない。
//! しかも生成物は `include!` で取り込まれ物理と論理のモジュールが一致しないため、計測処理では生成物の `super::型` を物理のパスから解決できない。
//! 単独の `cargo xtask type-metrics` と、conform の型ごとの分量の経過観察の検査と親の型を丸ごと受け取る自由関数の検査が、同じこの値から観測を得る。
//! 入口ごとに除き方を書くと、片方だけが生成物やテストの型を数える食い違いが起きるためである。除いた生成物とテストのファイルはListとして返し、呼び出し側が件数と名前を報告する。
//! 生成物の見分けは conform の `Graphiteの生成物の振り分け`(見出しと生成元の宣言の結び付き)に任せ、ここでは判定しない。
//!
//! テストのコードも同じ観測から除く。回帰テストにはA〜Dを当てない規約と合わせ、テストの型とimplが責務の集中の判定に出ないようにするためである。
//! 除くのは、`tests`・`examples`・回帰テストディレクトリなどテストのためのファイルと(`テストのためのファイルか`)、`#[cfg(test)] mod 名前;` の宣言だけで取り込まれるファイルと、そのファイルの下のモジュールのファイル(`テストのファイルの取り込み`)である。
//! ファイルの中の `#[cfg(test)]` を付けた項目は、1ファイルの走査処理では数えない(`scan`)。`#[cfg(not(test))]` は数える。

use std::path::PathBuf;

use super::error::型計測Error;
use super::try_走査対象の原文を集める;
use super::ファイルの観測def::ファイルの観測;
use crate::conform::graphiteのコード::Graphiteの生成物の振り分け;
use crate::conform::テストのファイル::テストのためのファイルか;
use crate::conform::テストのファイルの取り込みdef::テストのファイルの取り込み;
use crate::conform::見本の緩い規約::{ゲームのルールの見本の区画, 見本から外す検査Kind};
use crate::conform::走査した原文の一覧::走査した原文List;
use crate::リポジトリのパス::リポジトリの中のパス;

/// @explain Graphiteの生成物とテストのコードを除いたファイルごとの観測。除いた生成物とテストのファイルのパスを一緒に持つ。
pub struct 生成物とテストのコードを除いた観測 {
    pub 観測list: Vec<ファイルの観測>,
    pub 除いた生成物list: Vec<PathBuf>,
    pub 除いたテストのファイルlist: Vec<PathBuf>,
}

impl 生成物とテストのコードを除いた観測 {
    /// @explain 走査対象のRustファイルを読み、生成物を除いて観測へ写す。
    pub fn try_fromリポジトリ(リポジトリ: &リポジトリの中のパス) -> Result<Self, 型計測Error> {
        Ok(Self::from原文list(&走査した原文List::new(try_走査対象の原文を集める(リポジトリ)?)))
    }

    /// @explain 読んだ原文のListから、見出しで認めた生成物とテストのファイルを除いて観測へ写す。
    pub fn from原文list(原文list: &走査した原文List) -> Self {
        let 生成物 = Graphiteの生成物の振り分け::from原文一覧(原文list);
        let テスト側の取り込み = テストのファイルの取り込み::from原文list(原文list);
        let mut 観測list = Vec::new();
        let mut 除いたテストのファイルlist = Vec::new();
        for (パス, 内容) in 原文list.並び().filter(|(パス, _)| !生成物.生成物か(パス) && ゲームのルールの見本の区画.当てるか(パス, 見本から外す検査Kind::型の分量の観測)) {
            if テストのためのファイルか(パス) || テスト側の取り込み.テストの側だけから取り込まれているか(パス) {
                除いたテストのファイルlist.push(パス.to_path_buf());
            } else {
                観測list.push(ファイルの観測::fromファイルの内容(パス.to_path_buf(), 内容));
            }
        }
        Self {
            観測list,
            除いた生成物list: 生成物.生成物list().to_vec(),
            除いたテストのファイルlist,
        }
    }
}
