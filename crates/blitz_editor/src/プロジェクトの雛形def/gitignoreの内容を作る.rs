//! @explain `.gitignore` の内容を作る工程。Git の管理から外す物は、直下の項目の表の「Git から外す」行から読み、フォルダー・自動保存のファイルの拡張子・ファイルの順に行にする。

use blitz_editor_core::{プロジェクトフォルダーの直下の項目, 直下の項目の形Kind, 自動保存の復旧};

const 先頭の説明: &str = "# ブリッツエディターが新しいプロジェクトの作成時に書いた。エディターが作る一時の物を Git の管理から外す。\n";

pub(super) fn calc内容() -> String {
    let 外す項目list = プロジェクトフォルダーの直下の項目::全部.into_iter().filter(|項目| 項目.gitから外すか());
    let (フォルダーのlist, ファイルのlist): (Vec<_>, Vec<_>) = 外す項目list.partition(|項目| 項目.形() == 直下の項目の形Kind::フォルダー);
    let mut 内容 = String::from(先頭の説明);
    for 行 in フォルダーのlist.into_iter().filter_map(プロジェクトフォルダーの直下の項目::gitから外す行) {
        内容.push_str(&format!("{行}\n"));
    }
    内容.push_str(&format!("*.{}\n", 自動保存の復旧::自動保存のファイルの拡張子()));
    for 行 in ファイルのlist.into_iter().filter_map(プロジェクトフォルダーの直下の項目::gitから外す行) {
        内容.push_str(&format!("{行}\n"));
    }
    内容
}
