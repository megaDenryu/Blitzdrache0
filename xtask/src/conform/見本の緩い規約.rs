use std::path::Path;

const 見本の区画: &str = "crates/blitz_game_rules/src/見本";

pub(crate) fn 見本のコードか(パス: &Path) -> bool {
    let 区画 = Path::new(見本の区画);
    パス.extension().is_some_and(|拡張子| 拡張子 == "rs") && (パス == 区画.with_extension("rs") || パス.starts_with(区画))
}

pub(super) fn conformで外した件数を表示する(ファイル一覧: &[std::path::PathBuf]) {
    let 件数 = ファイル一覧.iter().filter(|パス| 見本のコードか(パス)).count();
    println!("[xtask] conform: 見本のRustファイル{件数}件を行数・型の分量の経過観察、宣言の間のコメント、親の型を丸ごと受け取る自由関数、パスの組み立て、個体群の基盤の抽象名、設計オントロジーの対象から外す");
}
