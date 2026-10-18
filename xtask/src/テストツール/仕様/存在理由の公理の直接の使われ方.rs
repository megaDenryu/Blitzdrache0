//! 設計解釈マーカーごとの存在理由の公理が、処理が直に関係を張る型で成立し、処理に使われない型で反証されることを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「8. 命題(Proposition)」

use blitz_design_verification::関数の引数と戻り値の役目 as 役目;

use crate::テストツール::存在理由の公理の試験のグラフ::{使われ方, 公理, 証明済みか};
use crate::設計の検証::構造の法則::構造の法則の命題の集合を組む;

#[test]
fn 法則の集合は_MCommand_MStateMachineReadOnlyInput_MModelState_MUninterpretedInput_MCommandTuple_MModelEvent_の存在理由の公理の6つだけを持つ() {
    let 集合 = 構造の法則の命題の集合を組む();
    assert_eq!(集合.命題一覧().len(), 6);
    for マーカー名 in ["MCommand", "MStateMachineReadOnlyInput", "MModelState", "MUninterpretedInput", "MCommandTuple", "MModelEvent"] {
        公理(マーカー名);
    }
}

#[test]
fn 六つの公理のどれも処理が直に関係を張る型では成立し処理に使われない型では反例になる() {
    let 使われ方一覧: [(&'static str, &'static [役目]); 6] = [
        ("MCommand", &[役目::変換用の素材にする]),
        ("MStateMachineReadOnlyInput", &[役目::参照する]),
        ("MModelState", &[役目::変換用の素材にする, 役目::生成する]),
        ("MUninterpretedInput", &[役目::変換用の素材にする]),
        ("MCommandTuple", &[役目::変換用の素材にする]),
        ("MModelEvent", &[役目::生成する]),
    ];
    for (マーカー名, 種類) in 使われ方一覧 {
        assert!(証明済みか(マーカー名, 使われ方::処理が直に関係を張る(種類)), "{マーカー名}: 直に使われる型で成立しない");
        assert!(!証明済みか(マーカー名, 使われ方::使われない), "{マーカー名}: 処理に使われない型が反例にならない");
    }
}

#[test]
fn 処理が張る関係の種類が公理の求める種類と違うとき直に使われたことにならない() {
    assert!(!証明済みか("MCommand", 使われ方::処理が直に関係を張る(&[役目::生成する])), "生成されるだけのコマンドを変換用の素材にされたと数えた");
    assert!(
        !証明済みか("MStateMachineReadOnlyInput", 使われ方::処理が直に関係を張る(&[役目::変換用の素材にする])),
        "変換用の素材にされるだけの規則を参照されたと数えた"
    );
    assert!(!証明済みか("MModelEvent", 使われ方::処理が直に関係を張る(&[役目::変換用の素材にする])), "変換用の素材にされるだけのイベントを生成されたと数えた");
}
