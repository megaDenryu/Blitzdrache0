//! atmosphere_transmittance.slang・atmosphere_multiscatter.slang・atmosphere_skyview.slang・atmosphere_aerial.slang・distant_environment.slangの入力とコンパイル入口と出力名の対応表。

use super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(super) const コンパイル表: [コンパイル対象; 5] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("atmosphere_transmittance.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::大気のベイク済み画像の大気透過率)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("atmosphere_multiscatter.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::大気のベイク済み画像の大気多重散乱)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("atmosphere_skyview.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::大気のベイク済み画像の大気スカイビュー)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("atmosphere_aerial.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::大気のベイク済み画像の大気空中遠近)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("distant_environment.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::遠方環境)],
    ),
];
