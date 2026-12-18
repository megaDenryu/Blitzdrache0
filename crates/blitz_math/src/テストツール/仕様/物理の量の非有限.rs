//! @contract @see 物理の量を作る関数が非数と無限大を拒む(`new` は panic し、`try_new` は型付きエラーを返す)ことと、有限の値は受け入れることをテストする。
//!
//! 表の1行は単位の型1つであり、見本を足すときは型の `new` と `try_new` を `見本` へ渡す1行を足す。
//! 参照: `_doc/設計/エンジンのAPI/blitz_mathのAPI.md`「1.1 作り方と失敗」

use crate::{
    キログラムメートル, キログラム平方メートル, ニュートン, ニュートンメートル, ニュートンメートル秒, ニュートン秒, メートル, メートル毎秒, メートル毎秒毎秒, ラジアン, ラジアン毎秒, 単位の量の生成Error, 大域メートル, 大域秒, 平方メートル, 秒,
    逆メートル,
};

use std::panic::{AssertUnwindSafe, catch_unwind};

struct 物理の量の見本 {
    名前: &'static str,
    拒まれたか: Box<dyn Fn(f32) -> bool>,   // `try_new` が非有限値のエラーを返すか。倍精度の型には f64::from で広げた値を渡す
    落ちたか: Box<dyn Fn(f32) -> bool>,     // `new` が panic したか
    受け入れたか: Box<dyn Fn(f32) -> bool>, // `try_new` が Ok を返し `new` が panic しないか
}

fn 見本<量: 'static>(名前: &'static str, 作る: fn(f32) -> 量, 検査付きで作る: fn(f32) -> Result<量, 単位の量の生成Error>) -> 物理の量の見本 {
    物理の量の見本 {
        名前,
        拒まれたか: Box::new(move |値| matches!(検査付きで作る(値), Err(単位の量の生成Error::非有限値 { .. }))),
        落ちたか: Box::new(move |値| catch_unwind(AssertUnwindSafe(|| 作る(値))).is_err()),
        受け入れたか: Box::new(move |値| 検査付きで作る(値).is_ok() && catch_unwind(AssertUnwindSafe(|| 作る(値))).is_ok()),
    }
}

#[rustfmt::skip]
fn 物理の量の見本一覧() -> [物理の量の見本; 16] {
    [
        見本("メートル", メートル::new, メートル::try_new),
        見本("秒", 秒::new, 秒::try_new),
        見本("ラジアン", ラジアン::new, ラジアン::try_new),
        見本("メートル毎秒", メートル毎秒::new, メートル毎秒::try_new),
        見本("メートル毎秒毎秒", メートル毎秒毎秒::new, メートル毎秒毎秒::try_new),
        見本("ラジアン毎秒", ラジアン毎秒::new, ラジアン毎秒::try_new),
        見本("平方メートル", 平方メートル::new, 平方メートル::try_new),
        見本("逆メートル", 逆メートル::new, 逆メートル::try_new),
        見本("ニュートン", ニュートン::new, ニュートン::try_new),
        見本("ニュートン秒", ニュートン秒::new, ニュートン秒::try_new),
        見本("ニュートンメートル", ニュートンメートル::new, ニュートンメートル::try_new),
        見本("ニュートンメートル秒", ニュートンメートル秒::new, ニュートンメートル秒::try_new),
        見本("キログラムメートル", キログラムメートル::new, キログラムメートル::try_new),
        見本("キログラム平方メートル", キログラム平方メートル::new, キログラム平方メートル::try_new),
        見本("大域メートル", |値| 大域メートル::new(f64::from(値)), |値| 大域メートル::try_new(f64::from(値))),
        見本("大域秒", |値| 大域秒::new(f64::from(値)), |値| 大域秒::try_new(f64::from(値))),
    ]
}

#[test]
fn 物理の量はnewが非有限でpanicしtry_newが非有限を拒み有限の値は受け入れる() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 物理の量の見本一覧() {
        for 入力 in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            if !(見本.拒まれたか)(入力) {
                失敗一覧.push(format!("見本「{}」: try_newが入力{入力}を拒まなかった", 見本.名前));
            }
            if !(見本.落ちたか)(入力) {
                失敗一覧.push(format!("見本「{}」: newが入力{入力}でpanicしなかった", 見本.名前));
            }
        }
        for 入力 in [0.0, 1.0, -2.5] {
            if !(見本.受け入れたか)(入力) {
                失敗一覧.push(format!("見本「{}」: 有限の入力{入力}が受け入れられなかった", 見本.名前));
            }
        }
    }
    assert!(
        失敗一覧.is_empty(),
        "{}",
        失敗一覧.join(
            "
"
        )
    );
}
