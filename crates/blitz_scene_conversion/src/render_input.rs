//! engineの描画対象一覧をrenderの非空な描画シーン素材へ変換し、同じ走査で可視判定の材料とプリミティブ描画項目も作る。
//! 3つを同じ走査で作るのは、可視個体選択もプリミティブ描画項目の可視個体区間参照も束の中での描画対象添字で引かれ、その添字がここで決まる並び順そのものだからである。
//! 走査順と配置の複製だけをここが決め、描画対象1つぶんを3つへ写す工程は`tray`が持つ。

#[path = "render_input/anchor.rs"]
mod anchor;
#[cfg(test)]
#[path = "render_input/anchor_tests.rs"]
mod anchor_tests;
#[path = "render_input/error.rs"]
mod error;
#[path = "render_input/instance_transforms.rs"]
mod instance_transforms;
#[path = "render_input/layout.rs"]
mod layout;
#[cfg(test)]
#[path = "render_input/layout_tests.rs"]
mod layout_tests;
#[path = "render_input/material_slots.rs"]
mod material_slots;
#[path = "render_input/tray.rs"]
mod tray;
#[cfg(test)]
#[path = "render_input/tray_tests.rs"]
mod tray_tests;
#[path = "render_input/visibility_material.rs"]
mod visibility_material;

use blitz_engine::primitive_draw_item::プリミティブ描画項目一覧;
use blitz_engine::{シーンデータ, チャンク座標};
use blitz_render::{描画シーン素材, 描画対象の添字};

pub use error::描画入力エラー;

use super::conversion_materials::シーンを描画入力へ写す材料;
use super::convert;
use super::draw_object_layout::描画対象の並べ方;
use super::object_count::描画対象数;
use super::群可視材料の登録の定義::群可視材料の登録;

/// 1つの束へ載せる描画入力の一式。描画シーン素材はレンダラーが、登録一式はアプリが持つ2つの台帳が受け取る。
pub struct 束の描画入力 {
    pub 描画シーン: 描画シーン素材,
    pub 登録一式: 束の登録一式,
}

impl 束の描画入力 {
    /// 呼び出し側が決めた描画対象へ、スキンと布を付ける。付けないものは`None`で渡す。どの描画対象へ付けるかはシーンの形式に固有の決まりであり、変換は知らない。
    pub fn スキンと布を付ける(&mut self, 付ける描画対象: 描画対象の添字, スキン: Option<blitz_render::スキンメッシュ素材>, 布: Option<blitz_render::布素材>) -> Result<(), 描画入力エラー> {
        if let Some(スキン) = スキン {
            self.描画シーン.スキンを付ける(付ける描画対象, スキン)?;
        }
        if let Some(布) = 布 {
            self.描画シーン.布を付ける(付ける描画対象, 布)?;
        }
        Ok(())
    }
}

/// レンダラーへ描画シーンを渡した後に、同じ束IDでアプリの台帳へ入れる2つ。束の解除では同じ束IDで2つとも消える。
pub struct 束の登録一式 {
    pub 可視材料一覧: Vec<群可視材料の登録>,
    pub プリミティブ描画項目一覧: プリミティブ描画項目一覧,
}

/// シーンを、`束座標`のチャンクに載せる束の描画入力へ変換する。描画の基準原点はこの座標から導出し、シーン内の全描画対象がこの座標を所有チャンクに持つことを検証する。
pub fn シーンを束の描画入力へ変換する(
    シーン: &シーンデータ, 並べ方: 描画対象の並べ方, 束座標: チャンク座標, 材料: シーンを描画入力へ写す材料<'_>
) -> Result<束の描画入力, 描画入力エラー> {
    let 大域の基準原点 = anchor::基準原点を導出する(シーン, 束座標, 材料.大域平行移動(), 材料.チャンク一辺())?;
    let 件数 = 並べ方.件数.map_or(シーン.描画対象一覧().len(), 描画対象数::件数として取り出す);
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
