//! @contract @external @see 検収の実行名が、ファイル名として危ない文字列を型付きエラーで拒むことを守る。この文字列は Windows のファイル名になるため、区切り・点・予約された装置の名前は、起動までは成功して読み戻しで初めて破れる。
//! 参照: `xtask/src/acceptance/検収の実行名def.rs` の冒頭の説明

use crate::acceptance::検収の実行名;

struct 危ない文字列の見本 {
    名前: &'static str,
    文字列一覧: &'static [&'static str],
}

#[test]
fn 検収の実行名はファイル名として危ない文字列を型付きエラーで拒む() {
    let 見本一覧 = [
        危ない文字列の見本 {
            名前: "パスの区切りとドライブの区切りを含む文字列",
            文字列一覧: &["外/flat", "外\\flat", "C:flat"],
        },
        危ない文字列の見本 {
            名前: "点を含む文字列と点で終わる文字列",
            文字列一覧: &["flat.post", "flat."],
        },
        危ない文字列の見本 {
            名前: "windowsの予約された装置の名前(大文字小文字を問わない)",
            文字列一覧: &["CON", "con", "Nul", "aux", "COM1", "lpt9", "PRN"],
        },
    ];
    let mut 失敗一覧 = Vec::new();
    for 見本 in 見本一覧 {
        for 文字列 in 見本.文字列一覧 {
            if 検収の実行名::try_new(文字列).is_ok() {
                失敗一覧.push(format!("見本「{}」: {文字列}が通った", 見本.名前));
            }
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
