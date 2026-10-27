//! 足場テスト: 素データと仕様データの変換が、素データの形と仕様データの JSON の形が同じという前提のまま往復することを確かめる。任務の検収で消す。
#![allow(clippy::unwrap_used)]

use blitz_spec_editing_core::仕様データ;

use super::仕様データの素データ;

const 複数のシートを持つ素データのJSON: &str = concat!(
    r#"[{"id":"sheet_1","name":"キャラクター仕様","unionName":"Character","description":"","valueObjects":[{"name":"Element","baseType":"enum","options":["火","水"]}],"#,
    r#""variants":[{"tag":"Player","columns":[{"key":"id","type":"autoid","prefix":"No."},{"key":"element","type":"Element","options":["火","水"]}],"rows":[{"id":"No.1","element":"火"}]}]},"#,
    r#"{"id":"sheet_2","name":"道具仕様","unionName":"Item","description":"","valueObjects":[],"variants":[]}]"#,
);

#[test]
fn 新しい編集ファイルの素データは仕様データへ戻すと元と同じになる足場tests() {
    let 元 = 仕様データ::default();
    let 戻した = 仕様データの素データ::from仕様データ(&元).try_into仕様データ().unwrap();
    assert_eq!(戻した, 元);
}

#[test]
fn 複数のシートを持つ素データは仕様データを経由しても元と同じになる足場tests() {
    let 素データ: 仕様データの素データ = serde_json::from_str(複数のシートを持つ素データのJSON).unwrap();
    let ファイル = 素データ.clone().try_into仕様データ().unwrap();
    assert_eq!(仕様データの素データ::from仕様データ(&ファイル), 素データ);
}

#[test]
fn 形に合わない素データは仕様データへ変換できない足場tests() {
    let 欄の足りない素データ: Result<仕様データの素データ, _> = serde_json::from_str(r#"[{"id":"sheet_1"}]"#);
    assert!(欄の足りない素データ.is_err());
}
