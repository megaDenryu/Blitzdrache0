use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::クレート依存の一覧の定義::クレート名;
use super::super::クレート依存の一覧の定義::試験の一時ディレクトリの定義::試験の一時ディレクトリ;
use super::{リポジトリに頼る書き方の判定, 指定したクレートのソースを検査する, 検査するエディターのクレート};
use std::error::Error;

#[test]
fn 入口は指定した全てのクレートの全てのソースを走査する() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::作る()?;
    let mut クレート一覧 = Vec::new();
    let mut 期待する違反のパス = Vec::new();
    for 名前 in ["editor", "moved_view", "parts"] {
        let 置き場 = 一時.パス().join(名前);
        std::fs::create_dir_all(置き場.join("src/nested"))?;
        std::fs::write(置き場.join(パッケージ宣言のファイル名), format!("[package]\nname = \"{名前}\"\n"))?;
        let 違反のパス = 置き場.join("src/nested/part.rs");
        std::fs::write(&違反のパス, "fn 読む() { let 場所 = std::env::current_dir(); }\n")?;
        std::fs::write(置き場.join("src/lib.rs"), "fn 正常() {}\n")?;
        期待する違反のパス.push(違反のパス);
        クレート一覧.push(検査するエディターのクレート::置き場所を指して作る(クレート名::宣言の名前から作る(名前), 置き場));
    }
    let 判定 = リポジトリに頼る書き方の判定::最上位の名前一覧から作る(vec!["assets".to_string()]);
    let 報告 = 指定したクレートのソースを検査する(&クレート一覧, &判定)?;
    assert_eq!(報告.検査した件数一覧()[0].件数(), 3);
    assert_eq!(報告.検査した件数一覧().len(), 4);
    assert!(報告.検査した件数一覧()[1..].iter().all(|件数| 件数.件数() == 2));
    let 違反のパス: Vec<_> = 報告.違反一覧().iter().map(|違反| 違反.パス.clone()).collect();
    assert_eq!(違反のパス, 期待する違反のパス);
    Ok(())
}
