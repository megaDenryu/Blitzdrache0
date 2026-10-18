//! エディターのコアが、レンダラーのクレートへ直接にも他のクレートを経由しても依存できないことを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「層と依存の向き」

use std::path::Path;

use crate::conform::cargo設定ファイルの解析::パッケージ宣言のファイル名;
use crate::conform::エディターのコアの描画依存の検査::一覧から検査する;
use crate::conform::クレート依存の一覧def::クレート依存の一覧;

const 描画を知らないコア: &[&str] = &["blitz_chunk_editing_core", "blitz_editor_core"];
const 禁じる描画クレート: &str = "blitz_render";

fn コアの宣言がある一覧を作る(依存節: &str) -> クレート依存の一覧 {
    let mut 一覧 = クレート依存の一覧::new();
    for 名前 in 描画を知らないコア {
        宣言を足す(&mut 一覧, 名前, 依存節);
    }
    一覧
}

fn 宣言を足す(一覧: &mut クレート依存の一覧, 名前: &str, 依存節: &str) {
    let パス = Path::new(名前).join(パッケージ宣言のファイル名);
    一覧.宣言を足す(&パス, &format!("[package]\nname = \"{名前}\"\n{依存節}"));
}

#[test]
fn エディターのコアが他のクレートを経由してレンダラーのクレートへ依存すると経路を名指して違反にする() {
    let 依存節 = "[dependencies]\nmiddle = { path = \"../middle\" }\n";
    let mut 変更前 = コアの宣言がある一覧を作る(依存節);
    宣言を足す(&mut 変更前, "middle", "");
    assert!(一覧から検査する(変更前, Path::new("crates")).違反一覧().is_empty());
    let mut 変更後 = コアの宣言がある一覧を作る(依存節);
    宣言を足す(&mut 変更後, "middle", &format!("[dependencies]\n{禁じる描画クレート} = \"1\"\n"));
    let 報告 = 一覧から検査する(変更後, Path::new("crates"));
    assert_eq!(報告.違反一覧().len(), 描画を知らないコア.len());
    for (違反, コア) in 報告.違反一覧().iter().zip(描画を知らないコア) {
        assert!(違反.説明.contains(&format!("{コア} → middle → {禁じる描画クレート}")));
    }
}

#[test]
fn エディターのコアがレンダラーのクレートへ直接依存するか対象環境別の依存の節で依存すると違反にする() {
    for 見出し in ["[dependencies]", "[target.'cfg(windows)'.dependencies]"] {
        let 一覧 = コアの宣言がある一覧を作る(&format!("{見出し}\n{禁じる描画クレート} = \"1\"\n"));
        let 報告 = 一覧から検査する(一覧, Path::new("crates"));
        assert_eq!(報告.違反一覧().len(), 描画を知らないコア.len());
        assert!(報告.違反一覧()[0].説明.contains(&format!("{} → {禁じる描画クレート}", 描画を知らないコア[0])));
    }
}
