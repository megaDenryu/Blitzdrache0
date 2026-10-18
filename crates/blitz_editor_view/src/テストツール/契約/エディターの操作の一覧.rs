//! エディターの操作の一覧の契約は、宣言の行どうしが重ならないことを守る。

use crate::{エディターの操作の一覧, 近道のキー};

#[test]
fn 同じ操作を2つの行に宣言していない() {
    let mut 失敗一覧 = Vec::new();
    for (位置, 宣言) in エディターの操作の一覧.iter().enumerate() {
        let 重なり = エディターの操作の一覧.iter().skip(位置 + 1).find(|後の宣言| 後の宣言.操作() == 宣言.操作());
        if 重なり.is_some() {
            失敗一覧.push(format!("見本「{:?}」: 2つの行に宣言した", 宣言.操作()));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}

#[test]
fn 同じキーの組み合わせを2つの行の近道にしていない() {
    let 全部の近道: Vec<近道のキー> = エディターの操作の一覧.iter().flat_map(|宣言| 宣言.近道().並べる()).collect();
    let mut 失敗一覧 = Vec::new();
    for (位置, キー) in 全部の近道.iter().enumerate() {
        if 全部の近道[位置 + 1..].contains(キー) {
            失敗一覧.push(format!("見本「{}」: 2つの行の近道にした", キー.表記()));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
