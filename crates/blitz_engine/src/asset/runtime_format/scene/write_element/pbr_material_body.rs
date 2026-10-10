//! 種別番号の後に続く、金属粗さPBRの本体を書く工程。読み取り側の`read_element::pbr_material_body`と対になっており、
//! 片方だけを変えると往復が壊れるため、本体の並びを決める箇所を版の数だけ散らさない。
//!
//! 材質特徴集合はテクスチャのOption列からの導出だけを正本にするため、書き手が値を指定する経路を持たない。

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::書込先;
use super::material_element::try_係数を書く;
use super::texture::テクスチャを書く工程;
use crate::asset::pbr_material_data::金属粗さPBRデータ;

pub(super) fn try_書く(出力: &mut 書込先, 値: &金属粗さPBRデータ, テクスチャを書く: テクスチャを書く工程) -> Result<(), アセットの実行時形式の読み書きError> {
    出力.u32(値.特徴集合().生値());
    テクスチャを書く(出力, 値.ベースカラー.as_ref())?;
    テクスチャを書く(出力, 値.金属粗さ.as_ref())?;
    テクスチャを書く(出力, 値.法線マップ.as_ref())?;
    for 成分 in 値.ベースカラー係数 {
        try_係数を書く(出力, 成分)?;
    }
    try_係数を書く(出力, 値.金属度係数)?;
    try_係数を書く(出力, 値.粗さ係数)
}
