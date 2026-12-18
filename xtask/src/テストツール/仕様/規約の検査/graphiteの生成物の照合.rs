//! @contract @see graphite-check(Graphiteの生成物の照合)が、照合の対象と入れた生成器のバージョンを取りこぼさないことの仕様。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」のコード健康診断の標準列の graphite-check

use std::path::PathBuf;

use crate::conform::走査した原文の一覧::走査した原文List;
use crate::graphiteの生成物の照合::graphiteへの依存::graphiteに依存するか;
use crate::graphiteの生成物の照合::生成器のバージョン::{Graphiteの固定バージョン, 生成器のバージョンの食い違い};
use crate::graphiteの生成物の照合::生成物を持つパッケージ::生成物を持つパッケージList;

const コミット: &str = "8d264e19bd7c44c54d45316a17c10aa03cb9d9e3";

fn 固定のバージョン() -> Graphiteの固定バージョン {
    let 本文 =
        format!("[[package]]\nname = \"graphite-codegen\"\nsource = \"git+https://github.com/megaDenryu/Graphite#ffff\"\n\n[[package]]\nname = \"graphite\"\nversion = \"0.1.0\"\nsource = \"git+https://github.com/megaDenryu/Graphite#{コミット}\"\n");
    Graphiteの固定バージョン::依存のバージョンを固定したファイルの本文から読む(&本文).unwrap_or_else(|| panic!("graphite の固定のバージョンを読めなかった"))
}

fn 題材の原文一覧() -> 走査した原文List {
    let 宣言 = "graphite::dynamic_graph_schema! {\n    generated = \"generated/仮の図式の生成物.rs\";\n    schema 図式 { node 地点; }\n}\n";
    let 生成物 = "// このファイルは Graphite が生成したため手編集しないこと。\n// 生成元: src/仮の図式の宣言.rs:1\npub struct 地点Id;\n";
    走査した原文List::new(vec![
        (PathBuf::from("crates/仮の経路網/src/仮の図式の宣言.rs"), 宣言.to_string()),
        (PathBuf::from("crates/仮の経路網/src/generated/仮の図式の生成物.rs"), 生成物.to_string()),
        (PathBuf::from("crates/仮の別の網/src/lib.rs"), "pub struct 地点;\n".to_string()),
    ])
}

#[test]
fn パッケージの宣言のどの書き方のgraphiteへの依存もgraphiteに依存すると見分ける() {
    for 本文 in [
        "[dependencies]\ngraphite = { workspace = true }\n",
        "[dependencies]\n  graphite= { git = \"https://github.com/megaDenryu/Graphite\" }\n",
        "[dependencies]\ngraphite.workspace = true\n",
        "[dev-dependencies]\ngraphite = \"0.1\"\n",
        "[target.'cfg(windows)'.dependencies]\ngraphite = { workspace = true }\n",
        "[dependencies]\n型付きのグラフ = { package = \"graphite\", workspace = true }\n",
        "[dependencies.graphite]\nworkspace = true\n",
        "[dependencies.型付きのグラフ]\npackage = \"graphite\"\nworkspace = true\n",
    ] {
        assert!(graphiteに依存するか(本文), "graphiteへの依存を見分けなかった: {本文}");
    }
}

#[test]
fn 名前がgraphiteの包みのコミットだけを読み入れ直しのコマンドのrevへそのコミットを入れる() {
    assert_eq!(固定のバージョン().コミット(), コミット);
    assert!(固定のバージョン().生成器を入れるコマンド().contains(&format!("--rev {コミット}")));
    assert_eq!(
        Graphiteの固定バージョン::依存のバージョンを固定したファイルの本文から読む("[[package]]\nname = \"graphite\"\nsource = \"path+file:///C:/Graphite\"\n"),
        None
    );
}

#[test]
fn 入れた生成器の出どころのコミットが固定のバージョンと一致するときだけ通り別のコミットとパスからの導入と記録に無いときは食い違いにする() {
    let 記録 = |出どころ: &str| format!("[v1]\n\"graphite-cli 0.1.0 ({出どころ})\" = [\"cargo-graphite.exe\"]\n");
    let 版 = 固定のバージョン();
    assert_eq!(版.check入れた生成器(&記録(&format!("git+https://github.com/megaDenryu/Graphite?rev={コミット}#{コミット}"))), Ok(()));
    assert!(matches!(版.check入れた生成器(&記録("git+https://github.com/megaDenryu/Graphite#0da8f5c0")), Err(生成器のバージョンの食い違い::コミットが違う { .. })));
    assert!(matches!(
        版.check入れた生成器(&記録("path+file:///C:/devs/Graphite/crates/graphite-cli")),
        Err(生成器のバージョンの食い違い::コミットを確かめられない出どころ { .. })
    ));
    assert_eq!(版.check入れた生成器("[v1]\n"), Err(生成器のバージョンの食い違い::記録に生成器が無い));
}

#[test]
fn 生成物を持つパッケージが照合の対象に無ければそのパッケージを名指して落とす() {
    let 一覧 = 生成物を持つパッケージList::from原文一覧(&題材の原文一覧());
    assert_eq!(一覧.件数(), 1, "生成物を持つパッケージは仮の経路網の1件だけである");
    assert_eq!(一覧.照合の対象に無いパッケージ一覧(&[]), vec![PathBuf::from("crates/仮の経路網")]);
    assert_eq!(一覧.照合の対象に無いパッケージ一覧(&[PathBuf::from("crates/仮の別の網")]), vec![PathBuf::from("crates/仮の経路網")]);
}
