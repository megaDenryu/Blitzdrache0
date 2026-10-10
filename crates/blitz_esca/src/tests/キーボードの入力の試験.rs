//! 旅行者のキーボード入力解釈テスト(Issue #137)。

use crate::walking_direction::歩行方向;
use crate::キーボードの入力::キーボード歩行入力;
use crate::旅行者::旅行者の意図Command;

#[test]
fn 入力解釈_何も押していない時は静止になる() {
    let 入力 = キーボード歩行入力::default();
    assert_eq!(入力.to旅行者の意図(), 旅行者の意図Command::静止);
}

#[test]
fn 入力解釈_単一方向キーで該当方角へ歩く意図になる() {
    let 入力_上 = キーボード歩行入力::default().with上を押しているか(true);
    assert_eq!(入力_上.to旅行者の意図(), 旅行者の意図Command::歩く { 方向: 歩行方向::北() });

    let 入力_右 = キーボード歩行入力::default().with右を押しているか(true);
    assert_eq!(入力_右.to旅行者の意図(), 旅行者の意図Command::歩く { 方向: 歩行方向::東() });
}

#[test]
fn 入力解釈_相反するキー同時押しは相殺されて静止になる() {
    let 入力 = キーボード歩行入力::default()
        .with上を押しているか(true)
        .with下を押しているか(true)
        .with左を押しているか(true)
        .with右を押しているか(true);
    assert_eq!(入力.to旅行者の意図(), 旅行者の意図Command::静止);
}
