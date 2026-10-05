//! engineの描画対象一覧をrenderの非空な描画シーン素材へ変換し、同じ走査で可視判定の材料とプリミティブ描画項目も作る。
//! 3つを同じ走査で作るのは、可視個体選択もプリミティブ描画項目の可視個体区間参照も束の中での描画対象添字で引かれ、その添字がここで決まる並び順そのものだからである。
//! 走査順と配置の複製だけをここが決め、描画対象1つぶんを3つへ写す工程は`tray`が持つ。

mod anchor;
#[cfg(test)]
mod anchor_tests;
mod error;
mod instance_transforms;
mod layout;
#[cfg(test)]
mod layout_tests;
mod material_slots;
#[cfg(test)]
mod reader_tests;
mod tray;
#[cfg(test)]
mod tray_fixture;
#[cfg(test)]
mod tray_tests;
mod visibility_material;

use blitz_engine::primitive_draw_item::プリミティブ描画項目一覧;
use blitz_engine::{シーンデータ, チャンク座標};
use blitz_render::描画シーン素材;

pub(crate) use error::描画入力エラー;

/// 検査の材料。地表の層のタイルを持たない世界を選ぶのは、検査の材質がどれも標準金属粗さPBRであり、層のタイルを1枚も引かないためである。
#[cfg(test)]
fn 検査用の材料(タイル: &super::surface_layer_tiles::地表の層のタイル一式) -> シーンを描画入力へ写す材料<'_> {
    let 一辺 = blitz_engine::チャンク一辺::生成する(100.0).unwrap_or_else(|誤り| panic!("検査用チャンク一辺が不正だった: {誤り}"));
    シーンを描画入力へ写す材料::生成する(blitz_math::大域ワールド位置::原点(), Some(一辺), タイル)
}

#[cfg(test)]
fn 検査用の地表の層のタイル() -> super::surface_layer_tiles::地表の層のタイル一式 {
    super::surface_layer_tiles::地表の層のタイル一式::タイルを持たない世界
}

use super::conversion_materials::シーンを描画入力へ写す材料;
use super::convert;
use crate::app::visibility::群可視材料の登録;
use crate::error::起動エラー;

/// 1つの束へ載せる描画入力の一式。描画シーン素材はレンダラーが、登録一式はアプリが持つ2つの台帳が受け取る。
pub(crate) struct 束の描画入力 {
    pub(crate) 描画シーン: 描画シーン素材,
    pub(crate) 登録一式: 束の登録一式,
}

impl 束の描画入力 {
    /// ゲームが決めた描画対象(`スキンと布を付ける描画対象の添字`)へ、スキンと布を付ける。付けないものは`None`で渡す。
    pub(in crate::app) fn スキンと布を付ける(&mut self, スキン: Option<blitz_render::スキンメッシュ素材>, 布: Option<blitz_render::布素材>) -> Result<(), 起動エラー> {
        if let Some(スキン) = スキン {
            self.描画シーン.スキンを付ける(super::スキンと布を付ける描画対象の添字, スキン)?;
        }
        if let Some(布) = 布 {
            self.描画シーン.布を付ける(super::スキンと布を付ける描画対象の添字, 布)?;
        }
        Ok(())
    }
}

/// レンダラーへ描画シーンを渡した後に、同じ束IDでアプリの台帳へ入れる2つ。束の解除では同じ束IDで2つとも消える。
pub(crate) struct 束の登録一式 {
    pub(crate) 可視材料一覧: Vec<群可視材料の登録>,
    pub(crate) プリミティブ描画項目一覧: プリミティブ描画項目一覧,
}

pub(super) fn シーンを束の描画入力へ変換する(
    シーン: &シーンデータ, 並べ方: crate::cli::描画対象の並べ方, 束座標: チャンク座標, 材料: シーンを描画入力へ写す材料<'_>
) -> Result<束の描画入力, 起動エラー> {
    let 大域の基準原点 = anchor::基準原点を導出する(シーン, 束座標, 材料.大域平行移動(), 材料.チャンク一辺())?;
    let 件数 = 並べ方.件数.map_or(シーン.描画対象一覧().len(), crate::cli::描画対象数::件数として取り出す);
    let mut 受け皿 = tray::変換の受け皿::生成する(件数);
    // 位置は束の中での並び順、添字はシーンデータの中での並び順である。走査順が逆順のときだけ2つが食い違い、
    // 描画対象とその配置変換の対応は変わらないまま、束の中の並びだけが逆になる。
    for 位置 in 0..件数 {
        let 添字 = 並べ方.走査順.シーン内の添字へ写す(位置, 件数);
        let 元 = &シーン.描画対象一覧()[添字 % シーン.描画対象一覧().len()];
        let 変換 = 並べ方.件数.map_or(元.ローカルからワールド(), |_| 元.ローカルからワールド().合成する(layout::格子内の配置変換を求める(添字, 件数)));
        受け皿.積む(元, 位置, 大域の基準原点, 変換, 材料.地表の層のタイル())?;
    }
    Ok(受け皿.仕上げる())
}
