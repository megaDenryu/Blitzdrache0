//! @explain @contract @see チャンク目録ソースの読み込みが、欄が4つでない行・数でない座標・斜線で区切れない相対パス・目録の外へ出る相対パスを、行番号を添えて拒む仕様の回帰テスト。
//!
//! 表の1行は不正な行1つであり、見本を足すときは `不正な行一覧` へ1行を足す。宣言行は版2の正常なものを先頭に置くため、不正な行は常に2行目になる。
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「3.3 世界の広がりとチャンク目録ソース」

#![allow(clippy::unwrap_used)]

use crate::テストツール::テストディレクトリtest準備::{作り直す, 直下のファイル};
use crate::{try_チャンク目録ソースを読み込む, アセットのコンパイルError};

const 不正な行一覧: [(&str, &str); 7] = [
    ("欄が3つ", "0 0 chunk_a"),
    ("欄が5つ", "0 0 chunk_a a.heightgrid extra"),
    ("xが数でない", "x 0 chunk_a a.heightgrid"),
    ("zが数でない", "0 z chunk_a a.heightgrid"),
    ("相対パスが斜線の直後で終わる", "0 0 chunk_a dir/"),
    ("相対パスが目録の外へ出る", "0 0 chunk_a ../a.heightgrid"),
    ("相対パスが途中で目録の外へ出る", "0 0 chunk_a dir/../../a.heightgrid"),
];

fn 目録を読む(見本の番号: usize, 行: &str) -> Result<(), アセットのコンパイルError> {
    let ディレクトリ = 作り直す(&format!("目録の行の不正_{見本の番号}"));
    let ファイル = 直下のファイル(&ディレクトリ, "目録.txt");
    ファイル.try_一時ファイル経由で書き込む(format!("blitz_chunk_directory 2 256\n{行}\n").as_bytes()).unwrap();
    let 結果 = try_チャンク目録ソースを読み込む(&ファイル).map(|_| ());
    ディレクトリ.try_中身ごと消す().unwrap();
    結果
}

#[test]
fn 目録の不正な行は行番号を添えて拒む() {
    let mut 失敗一覧 = Vec::new();
    for (番号, (名前, 行)) in 不正な行一覧.iter().enumerate() {
        match 目録を読む(番号, 行) {
            Err(アセットのコンパイルError::チャンク目録ソース行不正 { 行番号: 2, .. }) => {}
            結果 => 失敗一覧.push(format!("{名前}: {結果:?}")),
        }
    }
    assert!(失敗一覧.is_empty(), "2行目の不正として拒まれなかった行: {失敗一覧:#?}");
}
