//! @explain @purpose 起動引数の文字列から、時刻と天空の配線のテストが使う起動設定を作る。テストが起動設定の値を手で組まずに引数の解析を通すのは、
//! 引数の既定値と解析エラーもテストの対象に含めるためである。

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use crate::cli::{try_parse引数, 起動モード, 起動要求, 起動設定};

impl 起動設定 {
    // @contract ゲーム実行の要求にならない引数はテストの書き誤りとして止める。
    pub(super) fn fromテスト用の起動引数(引数: &[&str]) -> Self {
        let 引数一覧: Vec<String> = 引数.iter().map(|語| (*語).to_string()).collect();
        let 起動要求::ゲーム実行(設定) = try_parse引数(&引数一覧).unwrap() else {
            panic!("{引数:?}がゲーム実行の要求にならなかった");
        };
        *設定
    }

    // @explain @purpose 起動モードをスモーク実行にした起動設定。再生の構成値を本番と同じ`try_to再生の構成値`で組むテストが使う。
    // スモーク実行にするのは、自動露出の経過秒を固定の刻みで進め、実時間を読まないためである。
    pub(super) fn fromスモーク実行のテストの起動引数(引数: &[&str]) -> Self {
        let mut 設定 = Self::fromテスト用の起動引数(引数);
        設定.モード = 起動モード::スモーク実行 { 描画機会の数: 1 };
        設定
    }
}
