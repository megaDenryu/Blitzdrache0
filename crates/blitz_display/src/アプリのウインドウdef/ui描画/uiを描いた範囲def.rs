//! @purpose @explain UIを描いた範囲は、提示画像にUIの色が混じりうる画素を、物理座標の矩形と切り抜いた三角形で表す。
//! 範囲の計算を有効にした起動では、描画ごとに分割前の形を調べる。メッシュの縁を含む三角形は、標本の画素を問い合わせたときに重なりを判定する。
//! 矩形と三角形のどちらも、形が画素へ寄る分を半画素外向きに見込む。

#[path = "uiを描いた範囲def/uiが覆う物理画素の三角形def.rs"]
mod uiが覆う物理画素の三角形def;
#[path = "uiを描いた範囲def/uiが覆う物理画素の矩形def.rs"]
mod uiが覆う物理画素の矩形def;
#[cfg(test)]
#[path = "uiを描いた範囲def/uiを描いた範囲tests.rs"]
mod uiを描いた範囲tests;
#[path = "uiを描いた範囲def/uiを描いた範囲の計算の有無def.rs"]
mod uiを描いた範囲の計算の有無def;
#[path = "uiを描いた範囲def/図形が描く範囲.rs"]
mod 図形が描く範囲;

pub use uiが覆う物理画素の矩形def::UIが覆う物理画素の矩形;
pub use uiを描いた範囲の計算の有無def::UIを描いた範囲の計算の有無;

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{ウインドウ寸法, 提示画像の中の物理画素の位置};

use uiが覆う物理画素の三角形def::UIが覆う物理画素の三角形;
pub(super) use 図形が描く範囲::図形が描く論理座標の範囲;

use super::{論理座標の矩形, 論理画素あたりの物理画素数};

/// @explain UIを描いた範囲とは、1回のUIの実行が提示画像の上に画素を描いた範囲を覆う、矩形と三角形の集まりのことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UIを描いた範囲 {
    矩形list: Vec<UIが覆う物理画素の矩形>,
    三角形list: Vec<UIが覆う物理画素の三角形>,
}

impl M不変Data for UIを描いた範囲 {}
impl MValueObject for UIを描いた範囲 {}

impl UIを描いた範囲 {
    pub fn from_uiが覆う物理画素の矩形list(矩形list: impl IntoIterator<Item = UIが覆う物理画素の矩形>) -> Self {
        Self {
            矩形list: 矩形list.into_iter().collect(),
            ..Self::default()
        }
    }

    /// @explain 描画時の倍率で図形を物理座標へ変換し、候補の画素をウインドウの内側へ収める。
    pub(super) fn from図形が描く範囲(図形list: Vec<図形が描く論理座標の範囲>, 倍率: 論理画素あたりの物理画素数, ウインドウ: ウインドウ寸法) -> Self {
        let mut 範囲 = Self::default();
        for 図形 in 図形list {
            match 図形 {
                図形が描く論理座標の範囲::矩形(矩形) => 範囲.矩形list.extend(矩形.calcウインドウの中のuiが覆う矩形(倍率, ウインドウ)),
                図形が描く論理座標の範囲::メッシュ { メッシュ, 切り抜き } => {
                    for 番号 in メッシュ.triangles() {
                        let [Some(始), Some(次), Some(終)] = 番号.map(|番号| usize::try_from(番号).ok().and_then(|番号| メッシュ.vertices.get(番号))) else {
                            continue;
                        };
                        let 頂点 = [始.pos, 次.pos, 終.pos];
                        範囲.三角形list.extend(UIが覆う物理画素の三角形::from論理座標の頂点(頂点, 切り抜き, 倍率, ウインドウ));
                    }
                }
            }
        }
        範囲
    }

    /// @explain 提示画像の中の位置の画素にUIの色が混じりうるか。
    pub fn 含むか(&self, 位置: 提示画像の中の物理画素の位置) -> bool {
        self.矩形list.iter().any(|矩形| 矩形.含むか(位置)) || self.三角形list.iter().any(|三角形| 三角形.含むか(位置))
    }
}
