//! @contract @see 依存の白リストの検査が、対象を絞った依存節の依存を読み落とさず、白リストの外の依存を素通りさせないことを確かめる。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」(依存を追加するときは採用審査と conform の白リスト更新が必須であること)

use std::path::Path;

use crate::conform::依存の白リスト::単一クレートを検査する;

struct 依存節の見本 {
    名前: &'static str,
    内容: &'static str,
    期待する違反の件数: usize,
}

#[test]
fn 対象を絞った依存節の依存も白リストの検査に入りリストの外の依存を違反にする() {
    let 見本一覧 = [
        依存節の見本 {
            名前: "対象を絞った依存節の白リストの外の依存は違反",
            内容: "[package]\nname = \"blitz_design\"\n[dependencies]\n[target.'cfg(windows)'.dependencies]\nwin32job = { workspace = true }\n",
            期待する違反の件数: 1,
        },
        依存節の見本 {
            名前: "対象を絞った依存節の白リストの中の依存は通す",
            内容: "[package]\nname = \"xtask\"\n[dependencies]\nctrlc = \"3\"\n[target.'cfg(windows)'.dependencies]\nwin32job = { workspace = true }\n",
            期待する違反の件数: 0,
        },
    ];
    for 見本 in 見本一覧 {
        let 違反一覧 = 単一クレートを検査する(Path::new("crates/例/Cargo.toml"), 見本.内容);
        assert_eq!(違反一覧.len(), 見本.期待する違反の件数, "{}: {:?}", 見本.名前, 違反一覧.iter().map(|違反| 違反.説明.as_str()).collect::<Vec<_>>());
    }
}
