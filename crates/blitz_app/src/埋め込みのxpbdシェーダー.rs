//! ビルド時に埋め込まれたxpbdの並列方式の計測のシェーダー。バイト列は`blitz_shader_spirv::xpbdの並列方式の計測`が持つ。

use blitz_render::xpbd_solver_bench_probe::XPBDシェーダー;
use blitz_shader_spirv::xpbdの並列方式の計測;

use crate::error::起動Error;
use blitz_display::埋め込みシェーダーの組み立てdef;

pub(crate) fn try_埋め込みxpbdシェーダーを生成する() -> Result<XPBDシェーダー, 起動Error> {
    Ok(XPBDシェーダー {
        積分: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::積分SPIRV)?,
        乗数零化: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::乗数零化SPIRV)?,
        原子加算の拘束: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::原子加算の拘束SPIRV)?,
        原子加算の適用: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::原子加算の適用SPIRV)?,
        彩色の拘束: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::彩色の拘束SPIRV)?,
        二段階の拘束: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::二段階の拘束SPIRV)?,
        二段階の集約: 埋め込みシェーダーの組み立てdef::try_コンピュートシェーダーを生成する(&xpbdの並列方式の計測::二段階の集約SPIRV)?,
    })
}
