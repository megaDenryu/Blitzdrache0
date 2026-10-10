//! 材質の絵の検収系コマンドの割り当て。command_catalogの`material_check`分類と同じ範囲(材質のデータが
//! 実機の画素まで届いていることを確かめる4件)を担当する。

use std::process::ExitCode;

use crate::材質の確認::{材質の再読み込みの描画, 複数の材質の描画, 小物の複数の材質の描画, 地表の層の描画};

pub(super) fn 材質検収コマンドを割り当てる(名前: &str) -> Option<ExitCode> {
    match 名前 {
        "prop-multi-material-draw" => Some(小物の複数の材質の描画::多材質小物の描画を確認する()),
        "multi-material-draw" => Some(複数の材質の描画::多材質シーンの描画を確認する()),
        "surface-layer-draw" => Some(地表の層の描画::地表の層の重ね合わせの描画を確認する()),
        "material-reload-draw" => Some(材質の再読み込みの描画::材質差し替えの描画を確認する()),
        _ => None,
    }
}
