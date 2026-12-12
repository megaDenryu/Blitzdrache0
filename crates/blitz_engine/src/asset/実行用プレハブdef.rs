//! 実行用プレハブを構築し、列をまたぐ参照と各要素の不変条件を保持する。

#[path = "実行用プレハブdef/スキンの頂点の重みdef.rs"]
mod スキンの頂点の重みdef;
#[path = "実行用プレハブdef/プレハブで描く物def.rs"]
mod プレハブで描く物def;
#[path = "実行用プレハブdef/プレハブの生成error.rs"]
mod プレハブの生成error;
#[path = "実行用プレハブdef/動く部分木の根def.rs"]
mod 動く部分木の根def;
#[path = "実行用プレハブdef/変換の確認.rs"]
mod 変換の確認;
#[path = "実行用プレハブdef/識別子と添字def.rs"]
mod 識別子と添字def;
#[path = "実行用プレハブdef/骨4本までの重みdef.rs"]
mod 骨4本までの重みdef;
#[path = "実行用プレハブdef/骨格への参照def.rs"]
mod 骨格への参照def;

use super::マテリアルデータdef::マテリアルデータ;
use super::実行時形式::scene::checkマテリアル係数;

pub use スキンの頂点の重みdef::スキンの頂点の重み;
pub use プレハブで描く物def::プレハブで描く物;
pub use プレハブの生成error::プレハブの生成Error;
pub use 動く部分木の根def::動く部分木の根;
pub use 識別子と添字def::{アセットの識別子の表記, 元のゲームオブジェクトの番号, 材質の添字, 根の添字};
pub use 骨4本までの重みdef::骨4本までの重み;
pub use 骨格への参照def::骨格への参照;

/// ゲームがプレハブを置いて描くための値。根と材質への参照は構築時に確認する。
#[derive(Debug, Clone, PartialEq)]
pub struct 実行用プレハブ {
    元のプレハブ: アセットの識別子の表記,
    骨格: Option<骨格への参照>,
    根の列: Vec<動く部分木の根>,
    材質の表: Vec<マテリアルデータ>,
    描く物の列: Vec<プレハブで描く物>,
}

impl 実行用プレハブ {
    pub fn try_new(
        元のプレハブ: アセットの識別子の表記, 骨格: Option<骨格への参照>, 根の列: Vec<動く部分木の根>, 材質の表: Vec<マテリアルデータ>, 描く物の列: Vec<プレハブで描く物>
    ) -> Result<Self, プレハブの生成Error> {
        動く部分木の根def::check根の列(&根の列)?;
        for 材質 in &材質の表 {
            if let マテリアルデータ::金属粗さPBR(値) = 材質 {
                for 係数 in 値.ベースカラー係数.into_iter().chain([値.金属度係数, 値.粗さ係数]) {
                    checkマテリアル係数(係数)?;
                }
            }
        }
        for 描く物 in &描く物の列 {
            描く物.check参照と形(&根の列, &材質の表, 骨格.as_ref())?;
        }
        Ok(Self {
            元のプレハブ,
            骨格,
            根の列,
            材質の表,
            描く物の列,
        })
    }

    pub fn 元のプレハブ(&self) -> &アセットの識別子の表記 {
        &self.元のプレハブ
    }

    pub fn 骨格(&self) -> Option<&骨格への参照> {
        self.骨格.as_ref()
    }

    pub fn 根の列(&self) -> &[動く部分木の根] {
        &self.根の列
    }

    pub fn 材質の表(&self) -> &[マテリアルデータ] {
        &self.材質の表
    }

    pub fn 描く物の列(&self) -> &[プレハブで描く物] {
        &self.描く物の列
    }
}
