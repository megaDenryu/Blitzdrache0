//! auto_exposure_histogram.slang・auto_exposure_resolve.slangの入力とコンパイル入口と出力名の対応表。

use super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(super) const コンパイル表: [コンパイル対象; 2] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("auto_exposure_histogram.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::自動露出の集計)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("auto_exposure_resolve.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::自動露出の導出と適応)],
    ),
];
