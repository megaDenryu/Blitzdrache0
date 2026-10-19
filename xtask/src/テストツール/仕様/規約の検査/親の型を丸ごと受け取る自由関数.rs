//! 親の型を丸ごと受け取る自由関数の検査が、自由関数のファイルを子孫に持つモジュールで定義された型だけを親とみなすことの仕様。
//! 参照: `.claude/規約/コード/分割.md` の「切り出しの根拠義務」の親の型を丸ごと受け取る自由関数の機械検査

use std::path::{Path, PathBuf};

use crate::conform::親の型を丸ごと受け取る自由関数::index::型の定義の索引;
use crate::型の分量::ファイルの観測;

#[test]
fn 自由関数のファイルを子孫に持つモジュールで定義された型を丸ごと受け取っていたら親の型を丸ごと受け取る自由関数として報告する() {
    let 観測一覧 = vec![ファイルの観測::fromファイルの内容(PathBuf::from("crates/blitz_app/src/app.rs"), "pub struct アプリ {\n    値: usize,\n}\n")];
    let 索引 = 型の定義の索引::from観測(&観測一覧);
    let 原文 = "fn 選ぶ(アプリ: &mut アプリ) {}\n";
    let 検出一覧 = 索引.find親の型を丸ごと受け取る自由関数(Path::new("crates/blitz_app/src/app/frame/action.rs"), 原文);
    assert_eq!(検出一覧.len(), 1);
    assert_eq!(検出一覧[0].型名, "アプリ");
    assert_eq!(検出一覧[0].関数名, "選ぶ");
}
