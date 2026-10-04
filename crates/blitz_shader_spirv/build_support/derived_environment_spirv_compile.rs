//! diffuse_irradiance.slang・specular_prefilter.slang・brdf_integration.slangの入力とコンパイル入口と出力名の対応表。

use super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(super) const コンパイル表: [コンパイル対象; 3] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("diffuse_irradiance.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::派生表現の拡散照度)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("specular_prefilter.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::派生表現の鏡面畳込み)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("brdf_integration.slang"),
        &[エントリ指定::コンピュートを指定する("computeMain", super::埋め込みシェーダーの宣言::派生表現の反射率積分表)],
    ),
];
