//! @explain @see 形の壊れた保存の内容は、落ちずに型付きのエラーで開くのを断ることを守る。見本は、配列でない・欄が無い・欄の種類が違う・JSON でない・空の内容である。
//! 確認は移植元のサーバーと同じく形(欄の有無と種類)だけであり、空の内容も形のエラーとして開けない。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「保存の形と編集ファイル」「回帰テスト」。

use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::{仕様データ, 仕様データのreadError};

struct 壊れた見本 {
    名前: &'static str,
    内容: &'static [u8],
    jsonとして読めないか: bool,
}

const 壊れた見本一覧: [壊れた見本; 5] = [
    壊れた見本 {
        名前: "配列でない",
        内容: include_bytes!("形の壊れた見本/配列でない.json"),
        jsonとして読めないか: false,
    },
    壊れた見本 {
        名前: "欄が無い",
        内容: include_bytes!("形の壊れた見本/欄が無い.json"),
        jsonとして読めないか: false,
    },
    壊れた見本 {
        名前: "欄の種類が違う",
        内容: include_bytes!("形の壊れた見本/欄の種類が違う.json"),
        jsonとして読めないか: false,
    },
    壊れた見本 {
        名前: "JSON でない",
        内容: include_bytes!("形の壊れた見本/JSONとして読めない.json"),
        jsonとして読めないか: true,
    },
    壊れた見本 {
        名前: "空",
        内容: include_bytes!("形の壊れた見本/空.json"),
        jsonとして読めないか: true,
    },
];

#[test]
fn 形の壊れた仕様データは型付きの誤りで開けない() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 壊れた見本一覧 {
        match 仕様データ::try_from保存の内容(&保存の内容::new(見本.内容.to_vec())) {
            Ok(_) => 失敗一覧.push(format!("{}: 開けてしまった", 見本.名前)),
            Err(仕様データのreadError::JSONとして読めない { .. }) if 見本.jsonとして読めないか => {}
            Err(仕様データのreadError::形に合わない { .. }) if !見本.jsonとして読めないか => {}
            Err(違う誤り) => 失敗一覧.push(format!("{}: 期待と違う誤りになった: {違う誤り}", 見本.名前)),
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
