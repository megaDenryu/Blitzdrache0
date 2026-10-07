//! Altキーの押し下げの試験。押した瞬間の描画で1回だけ答え、押し続けた描画では答えず、放して押し直すと再び答えることと、シフトキーで分けることと、Ctrl を押しているあいだは答えないことを確かめる。

use egui::Modifiers;

use super::Altキーの押し下げ;
use crate::道具へ渡すキー;

#[test]
fn 押した瞬間の描画で1回だけ答え押し続けた描画では答えない() {
    let mut 押し下げ = Altキーの押し下げ::押していない();
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::NONE), None);
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT), Some(道具へ渡すキー::Altキーを押した));
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT), None, "押し続けた描画で答えた");
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::NONE), None);
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT), Some(道具へ渡すキー::Altキーを押した), "放して押し直したのに答えなかった");
}

#[test]
fn シフトキーを押しながらなら前へ移すキーとして答える() {
    let mut 押し下げ = Altキーの押し下げ::押していない();
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT.plus(Modifiers::SHIFT)), Some(道具へ渡すキー::シフトキーを押しながらAltキーを押した));
}

#[test]
fn コントロールキーを押しているあいだに押したAltキーは答えず放すまで答え直さない() {
    let mut 押し下げ = Altキーの押し下げ::押していない();
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT.plus(Modifiers::CTRL)), None);
    assert_eq!(押し下げ.この描画の押した瞬間を読む(Modifiers::ALT), None, "Ctrl だけを放した描画を Alt の押し下げと取り違えた");
}
