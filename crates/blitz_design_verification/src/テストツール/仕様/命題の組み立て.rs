//! @explain @see 空の一覧から連言・選言・非空の命題一覧を組めないことを確認する。
//! 参照: `_doc/設計/エンジンのAPI/blitz_design_verificationのAPI.md`「2.1 命題と項」

use crate::{命題, 設計概念の識別用情報, 非空の命題List, 非空の命題Listの生成Error, 項};

/// @explain 1件の原子命題。1件の一覧から組む入力として使う。
fn 原子1件() -> 命題 {
    命題::fromテスト用のマーカー保有(項::名指した概念(設計概念の識別用情報::from型のモジュールパスと名前("blitz_esca::traveler", "旅行者")), "MEntity")
}

/// @explain 見本1件。落ちたときは名前を失敗の文に出す。
struct 見本 {
    名前: &'static str,
    検査する: fn() -> Result<(), String>,
}

fn 見本一覧() -> [見本; 4] {
    [
        見本 {
            名前: "空の一覧から連言を組む",
            検査する: 空の一覧から連言を組めない,
        },
        見本 {
            名前: "空の一覧から選言を組む",
            検査する: 空の一覧から選言を組めない,
        },
        見本 {
            名前: "try_newは空の一覧を拒み1件の一覧を1件として持つ",
            検査する: try_newは空の一覧を拒む,
        },
        見本 {
            名前: "from先頭と残りは残りの件数だけ件数を増やす",
            検査する: from先頭と残りは件数を増やす,
        },
    ]
}

fn 空の一覧から連言を組めない() -> Result<(), String> {
    let 結果 = 命題::try_連言を組む(Vec::new());
    if 結果 == Err(非空の命題Listの生成Error::並びが空である) {
        Ok(())
    } else {
        Err(format!("空の一覧の連言が並びが空であるエラーで拒まれなかった: {結果:?}"))
    }
}

fn 空の一覧から選言を組めない() -> Result<(), String> {
    let 結果 = 命題::try_選言を組む(Vec::new());
    if 結果 == Err(非空の命題Listの生成Error::並びが空である) {
        Ok(())
    } else {
        Err(format!("空の一覧の選言が並びが空であるエラーで拒まれなかった: {結果:?}"))
    }
}

fn try_newは空の一覧を拒む() -> Result<(), String> {
    let 空 = 非空の命題List::try_new(Vec::new());
    let 一件 = 非空の命題List::try_new(vec![原子1件()]).map(|一覧| 一覧.件数());
    if 空 == Err(非空の命題Listの生成Error::並びが空である) && 一件 == Ok(1) {
        Ok(())
    } else {
        Err(format!("try_newが空の一覧を拒まないか、1件の一覧の件数が1でない: 空={空:?}, 1件={一件:?}"))
    }
}

fn from先頭と残りは件数を増やす() -> Result<(), String> {
    let 一件 = 非空の命題List::from先頭と残り(原子1件(), Vec::new()).件数();
    let 二件 = 非空の命題List::from先頭と残り(原子1件(), vec![原子1件()]).件数();
    if (一件, 二件) == (1, 2) {
        Ok(())
    } else {
        Err(format!("先頭と残りの件数が1件と2件でない: {一件}件・{二件}件"))
    }
}

/// @contract @purpose 空の連言は要求を1件も見ないまま証明済みになり、空の選言は否定の下で同じ偽の証明を作るため、どちらも組めないようにする。
#[test]
fn 空の一覧から連言と選言と命題の一覧は組めない() {
    let 失敗一覧: Vec<String> = 見本一覧().iter().filter_map(|見本| (見本.検査する)().err().map(|理由| format!("見本「{}」: {理由}", 見本.名前))).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
