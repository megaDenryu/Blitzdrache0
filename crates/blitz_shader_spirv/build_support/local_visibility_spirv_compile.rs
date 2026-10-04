//! local_visibility_occlusion.slang・local_visibility_blur.slangの入力とコンパイル入口と出力名の対応表。

use super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(super) const コンパイル表: [コンパイル対象; 2] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("local_visibility_occlusion.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::局所可視性の遮蔽の標本化)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("local_visibility_blur.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::局所可視性の両側ぼかし)],
    ),
];
