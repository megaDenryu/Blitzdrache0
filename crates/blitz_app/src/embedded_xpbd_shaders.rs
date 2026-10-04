//! ビルド時に埋め込まれたxpbdの並列方式の計測のシェーダー。バイト列は`blitz_shader_spirv::xpbdの並列方式の計測`が持つ。

use blitz_render::xpbd_solver_bench_probe::XPBDシェーダー一式;
use blitz_render::コンピュートシェーダー;
use blitz_shader_spirv::xpbdの並列方式の計測;

use crate::error::起動エラー;

pub(crate) fn 埋め込みxpbdシェーダーを生成する() -> Result<XPBDシェーダー一式, 起動エラー> {
    Ok(XPBDシェーダー一式 {
        積分: コンピュートシェーダー::生成する(xpbdの並列方式の計測::積分SPIRV.to_vec())?,
        乗数零化: コンピュートシェーダー::生成する(xpbdの並列方式の計測::乗数零化SPIRV.to_vec())?,
        原子加算の拘束: コンピュートシェーダー::生成する(xpbdの並列方式の計測::原子加算の拘束SPIRV.to_vec())?,
        原子加算の適用: コンピュートシェーダー::生成する(xpbdの並列方式の計測::原子加算の適用SPIRV.to_vec())?,
        彩色の拘束: コンピュートシェーダー::生成する(xpbdの並列方式の計測::彩色の拘束SPIRV.to_vec())?,
        二段階の拘束: コンピュートシェーダー::生成する(xpbdの並列方式の計測::二段階の拘束SPIRV.to_vec())?,
        二段階の集約: コンピュートシェーダー::生成する(xpbdの並列方式の計測::二段階の集約SPIRV.to_vec())?,
    })
}
