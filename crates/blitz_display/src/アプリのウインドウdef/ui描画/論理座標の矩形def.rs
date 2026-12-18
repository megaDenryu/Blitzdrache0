//! @explain @purpose @contract @external @see 論理座標の矩形。eguiの論理座標(論理画素)で表した、左上の角と右下の角を持つ矩形である。
//! UIのクリップ矩形とシーンビューの内容の矩形は、どちらもこの型から同じ丸めで物理画素へ変換する。2つの辺が物理画素で一致し、シーンの絵とUIのシザー矩形のあいだに1画素の隙間も重なりもできないようにするためである。UIの形が覆う矩形だけは、egui が描く前に画素へ寄せて動いた辺の画素を漏らさないよう外向きに丸める(`calcウインドウの中のuiが覆う矩形`)。
//! 生成関数は非数の座標を拒み、無限大の座標は受ける。非数はどの端の内側か外側かを決められず、丸めの後に別の値として残るためである。
//! 無限大を受けるのは、eguiがクリップしないことを`Rect::EVERYTHING`(角が無限大の矩形)で表し、無限大はウインドウのどの端より外にあることが決まっていて、丸めが端へ収めるためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」の寸法の段落と残りの作業の手順(9)。

#[path = "論理座標の矩形def/物理画素へ丸めた矩形def.rs"]
mod 物理画素へ丸めた矩形def;

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{UIシザー矩形px, ウインドウ寸法, シーンを描く矩形};

use super::{UIが覆う物理画素の矩形, 論理画素あたりの物理画素数};
use 物理画素へ丸めた矩形def::物理画素へ丸めた矩形;

/// @explain eguiの論理座標で表した矩形。シーンビューの欄が知らせる内容の矩形を、呼び出し側がこの型へ変換して渡す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 論理座標の矩形 {
    eguiの矩形: egui::Rect,
}

impl M不変Data for 論理座標の矩形 {}
impl MValueObject for 論理座標の矩形 {}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 論理座標の矩形Error {
    /// @purpose 角の座標のどれかが非数であり、物理画素のどこへ丸めるかが決まらない。
    #[error("矩形の角の座標に非数がある: {0:?}")]
    非数の座標(egui::Rect),
}

impl M不変Data for 論理座標の矩形Error {}
impl MValueObject for 論理座標の矩形Error {}

impl 論理座標の矩形 {
    /// @explain @contract eguiの論理座標の矩形(最小の角が左上、最大の角が右下)から作る。角の座標のどれかが非数なら拒む。
    pub fn try_from_eguiの矩形(eguiの矩形: egui::Rect) -> Result<Self, 論理座標の矩形Error> {
        let 角の座標 = [eguiの矩形.min.x, eguiの矩形.min.y, eguiの矩形.max.x, eguiの矩形.max.y];
        if 角の座標.iter().any(|座標| 座標.is_nan()) {
            return Err(論理座標の矩形Error::非数の座標(eguiの矩形));
        }
        Ok(Self { eguiの矩形 })
    }

    /// @explain その描画のUIの実行が使った論理画素あたりの物理画素数で物理画素へ丸め、ウインドウの外へはみ出す分を切り詰めて、3Dの絵を描く矩形を決める。
    /// 丸めて切り詰めた面積が0なら、シーンを表示しないことを表す`None`を返す。返した矩形は`シーンを描く場所::矩形`で包んでレンダラーへ渡す。
    pub fn calcウインドウの中のシーンを描く矩形(self, 倍率: 論理画素あたりの物理画素数, ウインドウ: ウインドウ寸法) -> Option<シーンを描く矩形> {
        self.物理画素へ丸める(倍率).ウインドウの内側へ切り詰める(ウインドウ)
    }

    // @explain @external UIの形が描く範囲を、egui が描く前に画素へ寄せて動いた辺の画素を含めて外向きに物理画素へ丸め、ウインドウの外へはみ出す分を切り詰めた、UIが覆う矩形にする。面積が0なら `None` を返す。
    pub(crate) fn calcウインドウの中のuiが覆う矩形(self, 倍率: 論理画素あたりの物理画素数, ウインドウ: ウインドウ寸法) -> Option<UIが覆う物理画素の矩形> {
        物理画素へ丸めた矩形::from外向きに丸めたeguiの矩形(self.eguiの矩形, 倍率).toウインドウの内側のuiが覆う矩形(ウインドウ)
    }

    // @explain @coupled UIのクリップ矩形を、シーンを描く矩形と同じ丸めでシザー矩形にする。ウインドウの外の分はレンダラーがスワップチェーンの寸法で切り詰める。
    pub(crate) fn to_uiシザー矩形px(self, 倍率: 論理画素あたりの物理画素数) -> UIシザー矩形px {
        self.物理画素へ丸める(倍率).to_uiシザー矩形px()
    }

    fn 物理画素へ丸める(self, 倍率: 論理画素あたりの物理画素数) -> 物理画素へ丸めた矩形 {
        物理画素へ丸めた矩形::from角ごとに丸めたeguiの矩形(self.eguiの矩形, 倍率)
    }
}
