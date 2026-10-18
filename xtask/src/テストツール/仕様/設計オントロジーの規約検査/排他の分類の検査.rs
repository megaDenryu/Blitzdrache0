//! 排他の分類の仕様は、排他の組の両方を名乗る型を違反にし、下位の分類で分ける上位の分類を名乗る型が下位のどれも名乗らないことを違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{コマンド2つの定義, ソース, 組を足した内容, 違反の説明が期待どおりであることを確かめる, 違反の説明一覧};

const 識別子付きの旅行者: &str = "#[derive(Clone)]\npub struct 旅行者 {\n    識別子: 旅行者の識別子,\n}\nimpl MEntity for 旅行者 {\n    type 識別子 = 旅行者の識別子;\n    fn 識別子(&self) -> &旅行者の識別子 {\n        &self.識別子\n    }\n}\n";
const 解釈前の入力の定義: &str = "#[derive(Clone)]\npub struct キーの押下 {\n    pub 上: bool,\n}\nimpl M不変Data for キーの押下 {}\nimpl MUninterpretedInput for キーの押下 {}\n";

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static [&'static [&'static str]],
}

#[test]
fn 排他の組の両方を名乗る型は違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "不変エンティティと可変エンティティ",
            ソース一覧: vec![(
                "crates/a/src/x.rs",
                format!("{識別子付きの旅行者}impl M不変Data for 旅行者 {{}}\nimpl M不変Entity for 旅行者 {{}}\nimpl blitz_design::M可変Entity for 旅行者 {{}}\n"),
            )],
            期待する説明: &[&["M可変Entity `旅行者` は `M不変Entity` も名乗っている", "どちらか一方だけを名乗る"]],
        },
        見本 {
            見本の名前: "MParameter と MOptions",
            ソース一覧: vec![(
                "crates/a/src/x.rs",
                "#[derive(Clone)]\npub struct 描画の設定 {\n    pub 幅: u32,\n}\nimpl M不変Data for 描画の設定 {}\nimpl MParameter for 描画の設定 {}\nimpl MOptions for 描画の設定 {}\n".to_string(),
            )],
            期待する説明: &[&["MOptions `描画の設定` は `MParameter` も名乗っている"]],
        },
        見本 {
            見本の名前: "生入力と中間入力",
            ソース一覧: vec![("crates/a/src/x.rs", format!("{解釈前の入力の定義}impl MRawInput for キーの押下 {{}}\nimpl MNormalizedInput for キーの押下 {{}}\n"))],
            期待する説明: &[&["MNormalizedInput `キーの押下` は `MRawInput` も名乗っている"]],
        },
        見本 {
            見本の名前: "命令の組と必須入力の束",
            ソース一覧: vec![(
                "crates/a/src/x.rs",
                format!("{}impl MParameter for 胴体の命令 {{}}\n", 組を足した内容("#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: 水平移動の操作,\n}\n")),
            )],
            期待する説明: &[&["MParameter `胴体の命令` は `MCommandTuple` も名乗っている"]],
        },
        見本 {
            見本の名前: "不変データと共有される不変データ",
            ソース一覧: vec![(
                "crates/a/src/x.rs",
                "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\nimpl M不変Data for 地図 {}\n".to_string(),
            )],
            期待する説明: &[&["M共有される不変Data `地図` は `M不変Data` も名乗っている"]],
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
    // コマンドと命令の組の同時の名乗りは、ほかの規約の違反も一緒に出るため、期待する説明が含まれることで確かめる。
    let 同時に名乗る内容 = format!("{コマンド2つの定義}impl MCommandTuple for ジャンプの操作 {{}}\n");
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &同時に名乗る内容)]);
    assert!(
        説明一覧.iter().any(|説明| 説明.contains("MCommandTuple `ジャンプの操作` は `MCommand` も名乗っている")),
        "コマンドと命令の組を同時に名乗る: {説明一覧:?}"
    );
}

#[test]
fn 下位の分類で分ける上位の分類を名乗る型が下位のどれも名乗らないと違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "生入力と中間入力のどちらも名乗らない解釈前の入力",
            ソース一覧: vec![("crates/a/src/x.rs", 解釈前の入力の定義.to_string())],
            期待する説明: &[&["MUninterpretedInput `キーの押下` は `MRawInput` と `MNormalizedInput` のどちらも名乗っていない"]],
        },
        見本 {
            見本の名前: "別のモジュールの同名の型が生入力を名乗っても網羅は満たされない",
            ソース一覧: vec![
                ("crates/a/src/x.rs", 解釈前の入力の定義.to_string()),
                (
                    "crates/a/src/y.rs",
                    "#[derive(Clone)]\npub struct キーの押下;\nimpl M不変Data for キーの押下 {}\nimpl MUninterpretedInput for キーの押下 {}\nimpl MRawInput for キーの押下 {}\n".to_string(),
                ),
            ],
            期待する説明: &[&["MUninterpretedInput `キーの押下` は `MRawInput` と `MNormalizedInput` のどちらも名乗っていない"]],
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
}
