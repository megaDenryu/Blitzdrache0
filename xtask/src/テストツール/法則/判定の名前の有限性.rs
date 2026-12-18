//! @contract @rejected @external @see 大小を課す3つのメソッドが、非数と両向きの無限大を1つも通さないことを守る。非数だけを `partial_cmp` の `None` で落とす形は、負の無限大をどんな上限も下回って合格させ、正の無限大をどんな下限も上回って合格させる。
//! 参照: `xtask/src/acceptance/判定の名前def/順序を課すこと.rs`

#![allow(clippy::unwrap_used)]

use crate::acceptance::判定の名前;

const 判定名: 判定の名前 = 判定の名前::from定数("有限性の反証");

const 有限でない実測一覧: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

struct 課すメソッドの見本 {
    名前: &'static str,
    誤りの文: fn(f64) -> String,
}

#[test]
fn 大小を課す3つのメソッドは非数と正負の無限大をどれも条件を満たしたものとして通さない() {
    let 見本一覧 = [
        課すメソッドの見本 {
            名前: "上限を課すメソッド",
            誤りの文: |実測| 判定名.check上限(実測, 1.0).unwrap_err().to_string(),
        },
        課すメソッドの見本 {
            名前: "下限を課すメソッド",
            誤りの文: |実測| 判定名.check下限(実測, 1.0).unwrap_err().to_string(),
        },
        課すメソッドの見本 {
            名前: "許容の範囲を課すメソッド",
            誤りの文: |実測| 判定名.check許容の範囲(実測, 0.0, 1.0).unwrap_err().to_string(),
        },
    ];
    let mut 失敗一覧 = Vec::new();
    for 見本 in 見本一覧 {
        for 実測 in 有限でない実測一覧 {
            let 誤り = (見本.誤りの文)(実測);
            if !誤り.contains("有限でない") {
                失敗一覧.push(format!("見本「{}」: 実測{実測}が素通りした: {誤り}", 見本.名前));
            }
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
