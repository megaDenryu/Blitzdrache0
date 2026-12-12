//! 足場テスト: 出したコピーの束の番号の数え上げが、範囲の最初から小さい順に使い回さずに出し、範囲の最後を出した次に使い切りのエラーで断ることを確かめる。確かめ終えたら消す。
#![allow(clippy::unwrap_used)]

use blitz_render::描画束ID;

use super::super::{出したコピーの最初の番号, 出したコピーの最後の番号};
use super::出したコピーの束の番号の数え上げ;
use crate::動いている世界Error;

#[test]
fn 範囲の最初から小さい順に出す() {
    let mut 数え上げ = 出したコピーの束の番号の数え上げ::default();
    assert_eq!(数え上げ.try_新しい束idを割り当てる().unwrap(), 描画束ID::new(出したコピーの最初の番号));
    assert_eq!(数え上げ.try_新しい束idを割り当てる().unwrap(), 描画束ID::new(出したコピーの最初の番号 + 1));
}

#[test]
fn 範囲の最後を出した次は使い切りで断る() {
    let mut 数え上げ = 出したコピーの束の番号の数え上げ { 次の番号: 出したコピーの最後の番号 };
    assert_eq!(数え上げ.try_新しい束idを割り当てる().unwrap(), 描画束ID::new(出したコピーの最後の番号));
    assert!(matches!(数え上げ.try_新しい束idを割り当てる(), Err(動いている世界Error::出したコピーの束の番号の使い切り)));
    assert!(matches!(数え上げ.try_新しい束idを割り当てる(), Err(動いている世界Error::出したコピーの束の番号の使い切り)));
}
