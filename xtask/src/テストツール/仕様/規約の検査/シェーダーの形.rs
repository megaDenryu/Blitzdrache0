//! @contract @see @explain シェーダーの原文の形の検査が、正典式をGPU側へコピーした式が消えてコメントにしか残っていなければ違反にし、在ってはならない式を書き戻した行を行番号つきで違反にすることを確かめる。
//! 参照: `xtask/src/conform/シェーダーの形.rs` の冒頭(正典式のGPUの写しはCPU正本と同じ演算の順で書くという契約)
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「1. 規約の検査(cargo xtask conform)」

use crate::conform::シェーダーの形::{table, ファイル1つを検査する};

const 契約: table::原文の形の契約 = table::原文の形の契約 {
    パス: "shaders/検査.slang",
    在るべき文字列一覧: &["float v = wrap(a);"],
    在ってはならない文字列一覧: &["if (abs(v) > pi)"],
    守るもの: "検査",
};

#[test]
fn 正典式のgpuの写しの式が消えてコメントにしか残っていなければ違反になる() {
    assert_eq!(ファイル1つを検査する(&契約, "// float v = wrap(a);\n    float v = a;\n").len(), 1);
}

#[test]
fn 在ってはならない式を書き戻した行は違反として行番号つきで落ちる() {
    let 違反一覧 = ファイル1つを検査する(&契約, "    float v = wrap(a);\n    if (abs(v) > pi)\n");
    assert_eq!(違反一覧.len(), 1);
    assert_eq!(違反一覧[0].行番号, Some(2));
}
