//! ビルド時に埋め込まれた布シミュレーションのシェーダー(判断54)。
//! バイト列は`blitz_shader_spirv::布`が持つ。
//! ホットリロードは粒子・スキニングと同様に非対応(ビルド時コンパイルのみ)。

use blitz_render::indirect_lighting::契約別の描画シェーダー;
use blitz_render::{コンピュートシェーダー, シェーダー一式, 布シェーダー一式};
use blitz_shader_spirv::布::{
    シャドウ画素段SPIRV, シャドウ頂点SPIRV, ハッシュ格納SPIRV, ハッシュ消去SPIRV, 乗数零化SPIRV, 介入SPIRV, 仕上げSPIRV, 分離SPIRV, 床とカプセルの押し出しSPIRV, 拘束SPIRV, 描画画素段SPIRV, 描画頂点SPIRV, 曲げ拘束SPIRV, 目標の確定SPIRV,
    目標拘束SPIRV, 積分SPIRV, 遠方環境の描画画素段SPIRV, 頂点生成SPIRV,
};

use crate::error::起動エラー;

pub(crate) fn 埋め込み布シェーダーを生成する() -> Result<布シェーダー一式, 起動エラー> {
    Ok(布シェーダー一式 {
        介入: コンピュートシェーダー::生成する(介入SPIRV.to_vec())?,
        積分: コンピュートシェーダー::生成する(積分SPIRV.to_vec())?,
        目標の確定: コンピュートシェーダー::生成する(目標の確定SPIRV.to_vec())?,
        乗数零化: コンピュートシェーダー::生成する(乗数零化SPIRV.to_vec())?,
        拘束: コンピュートシェーダー::生成する(拘束SPIRV.to_vec())?,
        目標拘束: コンピュートシェーダー::生成する(目標拘束SPIRV.to_vec())?,
        曲げ拘束: コンピュートシェーダー::生成する(曲げ拘束SPIRV.to_vec())?,
        ハッシュ消去: コンピュートシェーダー::生成する(ハッシュ消去SPIRV.to_vec())?,
        ハッシュ格納: コンピュートシェーダー::生成する(ハッシュ格納SPIRV.to_vec())?,
        分離: コンピュートシェーダー::生成する(分離SPIRV.to_vec())?,
        床とカプセルの押し出し: コンピュートシェーダー::生成する(床とカプセルの押し出しSPIRV.to_vec())?,
        仕上げ: コンピュートシェーダー::生成する(仕上げSPIRV.to_vec())?,
        頂点生成: コンピュートシェーダー::生成する(頂点生成SPIRV.to_vec())?,
        描画: 契約別の描画シェーダー::生成する(描画頂点SPIRV.to_vec(), 描画画素段SPIRV.to_vec(), 遠方環境の描画画素段SPIRV.to_vec())?,
        シャドウ: シェーダー一式::生成する(シャドウ頂点SPIRV.to_vec(), シャドウ画素段SPIRV.to_vec())?,
    })
}
