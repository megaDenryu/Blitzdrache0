//! @contract 塗った材質の格子は、保存の形へ書いて読み戻すと同じ値になる。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::保存できるファイル;

use super::super::世界のファイルtest準備::{applyコマンド, 原点の範囲, 起伏のあるファイル};
use super::super::材質と見下ろし図のtest準備::材質の押し当てを作る;
use crate::世界のファイル;
use crate::地表材質::{地表材質の層, 材質Command, 材質のストローク};

#[test]
fn 塗った材質の格子は保存の形へ書いて読み戻すと同じ値になる() {
    let ファイル = 起伏のあるファイル();
    let 塗る = 材質Command::塗る {
        範囲: 原点の範囲(),
        ストローク: 材質のストローク::try_new(vec![材質の押し当てを作る(-12.0, 3.0, 地表材質の層::泥), 材質の押し当てを作る(-10.0, 2.0, 地表材質の層::砂)]).unwrap(),
    };
    let 塗った = applyコマンド(ファイル.clone(), 塗る);
    assert_ne!(塗った.材質の格子(), ファイル.材質の格子(), "塗っても格子が変わっていない");

    assert_eq!(世界のファイル::try_from保存の内容(&塗った.to保存の内容()).unwrap(), 塗った);
}
