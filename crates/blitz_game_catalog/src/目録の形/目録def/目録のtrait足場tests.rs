//! trait の記述と実装関係の読み書き、実装の問い、生成時のエラーを検査する。

use super::目録;
use crate::{
    ゲームの物のtraitの名前, ゲームの物のtraitの不変の識別子, ゲームの物のtraitの記述, ゲームの物の型の不変の識別子, ゲームの物の型の記述, 型の名前, 目録のファイルのparseError, 目録の生成Error
};

fn traitの識別子(文字列: &str) -> ゲームの物のtraitの不変の識別子 {
    ゲームの物のtraitの不変の識別子::try_from文字列(文字列.to_owned()).unwrap_or_else(|理由| panic!("{理由}"))
}

fn 型の識別子(文字列: &str) -> ゲームの物の型の不変の識別子 {
    ゲームの物の型の不変の識別子::try_from文字列(文字列.to_owned()).unwrap_or_else(|理由| panic!("{理由}"))
}

fn traitの記述(識別子: &str, 名前: &str) -> ゲームの物のtraitの記述 {
    let 名前 = ゲームの物のtraitの名前::try_from文字列(名前.to_owned()).unwrap_or_else(|理由| panic!("{理由}"));
    ゲームの物のtraitの記述::from識別子と名前(traitの識別子(識別子), 名前)
}

fn 扉の記述() -> ゲームの物の型の記述 {
    let 名前 = 型の名前::try_from文字列("扉".to_owned()).unwrap_or_else(|理由| panic!("{理由}"));
    ゲームの物の型の記述::try_from識別子と名前と欄list(型の識別子("扉"), 名前, vec![], vec![traitの識別子("開閉")]).unwrap_or_else(|理由| panic!("{理由}"))
}

#[test]
fn 目録のtraitと型の実装を読み書きできる() {
    let 元 = 目録::try_from記述list(vec![扉の記述()], vec![], vec![traitの記述("開閉", "開閉できる"), traitの記述("固定", "固定できる")]).unwrap_or_else(|理由| panic!("{理由}"));
    let 読んだ目録 = 目録::try_parse目録のファイルの中身(&元.to目録のファイルの中身()).unwrap_or_else(|理由| panic!("{理由}"));
    assert_eq!(読んだ目録, 元);
}

#[test]
fn 目録のtraitへの問いは登録済みの実装だけを真にする() {
    let 目録 = 目録::try_from記述list(vec![扉の記述()], vec![], vec![traitの記述("開閉", "開閉できる"), traitの記述("固定", "固定できる")]).unwrap_or_else(|理由| panic!("{理由}"));
    assert!(目録.型がtraitを実装するか(&型の識別子("扉"), &traitの識別子("開閉")));
    assert!(!目録.型がtraitを実装するか(&型の識別子("扉"), &traitの識別子("固定")));
    assert!(!目録.型がtraitを実装するか(&型の識別子("窓"), &traitの識別子("開閉")));
    assert!(!目録.型がtraitを実装するか(&型の識別子("扉"), &traitの識別子("施錠")));
}

#[test]
fn 目録のtraitの重複と登録漏れを断る() {
    assert_eq!(
        目録::try_from記述list(vec![扉の記述()], vec![], vec![]),
        Err(目録の生成Error::型が目録に無いtraitを実装する {
            型: 型の識別子("扉"),
            実装するtrait: traitの識別子("開閉")
        })
    );
    assert_eq!(
        目録::try_from記述list(vec![], vec![], vec![traitの記述("開閉", "開閉できる"), traitの記述("開閉", "固定できる")]),
        Err(目録の生成Error::ゲームの物のtraitの識別子が重なる(traitの識別子("開閉")))
    );
    let 最初の記述 = traitの記述("開閉", "開閉できる");
    let 重なる名前 = 最初の記述.名前().clone();
    assert_eq!(目録::try_from記述list(vec![], vec![], vec![最初の記述, traitの記述("固定", "開閉できる")]), Err(目録の生成Error::ゲームの物のtraitの名前が重なる(重なる名前)));
}

#[test]
fn 目録のtraitを持たない旧形式をバージョンで断る() {
    let 旧形式 = r#"{
        "形式のバージョン": {"リリースバージョン": 0, "開発バージョン": 0},
        "ゲームの物の型の記述list": [],
        "ゲームのコンポーネントの記述list": []
    }"#;
    let 結果 = 目録::try_parse目録のファイルの中身(旧形式);
    assert!(matches!(
        結果,
        Err(目録のファイルのparseError::形式のバージョンが合わない { 読んだバージョン, 読み書きするバージョン })
            if 読んだバージョン < 読み書きするバージョン
    ));
}
