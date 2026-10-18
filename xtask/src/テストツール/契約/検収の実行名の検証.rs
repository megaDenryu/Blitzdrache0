//! 検収の実行名が、ファイル名として危ない文字列を型付きエラーで拒むことを守る。この文字列は Windows のファイル名になるため、区切り・点・予約された装置の名前は、起動までは成功して読み戻しで初めて破れる。
//! 参照: `xtask/src/acceptance/検収の実行名def.rs` の冒頭の説明

use crate::acceptance::検収の実行名;

#[test]
fn 検収の実行名はパスの区切りとドライブの区切りを含む文字列を型付きエラーで拒む() {
    for 文字列 in ["外/flat", "外\\flat", "C:flat"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}

#[test]
fn 検収の実行名は点を含む文字列を型付きエラーで拒む() {
    assert!(検収の実行名::try_new("flat.post").is_err(), "点を含む文字列が通った");
    assert!(検収の実行名::try_new("flat.").is_err(), "点で終わる文字列が通った");
}

#[test]
fn 検収の実行名はwindowsの予約された装置の名前を大文字小文字を問わず型付きエラーで拒む() {
    for 文字列 in ["CON", "con", "Nul", "aux", "COM1", "lpt9", "PRN"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}
