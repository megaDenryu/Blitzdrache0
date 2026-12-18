//! @explain @external @contract ウインドウの中のカーソルの位置: OSが知らせるカーソルの位置を、ウインドウの内容の左上を原点とし、右と下へ物理画素の実数で測って持つ値。
//! winit の倍精度の位置を受けて物理画素の実数へ狭めるのは、この型の `from_winitの位置` の1か所だけであり、ほかの場所はこの型で受け渡す。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;
use blitz_editor_view::シーンビューの中の画素の位置;
use blitz_render::シーンを描く矩形;
use winit::dpi::PhysicalPosition;

/// @explain ウインドウの中のカーソルの位置とは、ウインドウの内容の左上を原点として、右と下へ物理画素の実数で測ったカーソルの位置のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ウインドウの中のカーソルの位置 {
    横: 物理画素の実数,
    縦: 物理画素の実数,
}

impl M不変Data for ウインドウの中のカーソルの位置 {}
impl MValueObject for ウインドウの中のカーソルの位置 {}

impl ウインドウの中のカーソルの位置 {
    /// @explain winit が知らせた物理画素の位置から作る。OSが単精度の有限の値に収まらない位置を知らせたら、カーソルの位置にならないため無い。
    pub(crate) fn from_winitの位置(位置: PhysicalPosition<f64>) -> Option<Self> {
        let 狭める = |値: f64| blitz_math::try_to単精度の無次元量(値).ok().and_then(物理画素の実数::new);
        Some(Self {
            横: 狭める(位置.x)?, 縦: 狭める(位置.y)?
        })
    }

    /// @explain @purpose ウインドウの中の横と縦の物理画素の位置から作る。エクスプローラーのプレハブをシーンビューへ落とした位置を、光線を求める入力にするために使う。
    pub(crate) fn from物理画素(横: 物理画素の実数, 縦: 物理画素の実数) -> Self {
        Self { 横, 縦 }
    }

    /// @explain 直前の位置から右へ動いた物理画素の数。左へ動いたなら負である。差が有限でなければ無い。
    pub(crate) fn 直前から横へ動いた画素(self, 直前: Self) -> Option<物理画素の実数> {
        self.横.引く(直前.横)
    }

    /// @explain 直前の位置から下へ動いた物理画素の数。上へ動いたなら負である。差が有限でなければ無い。
    pub(crate) fn 直前から縦へ動いた画素(self, 直前: Self) -> Option<物理画素の実数> {
        self.縦.引く(直前.縦)
    }

    /// @explain @contract この位置が、提示画像の中の矩形の上にあるか。矩形は左上の角を含み、右の縁と下の縁を含まない。整数の物理画素の座標(0〜65535)に収まらない矩形の上には無い。
    pub(crate) fn 矩形の上か(self, 矩形: シーンを描く矩形) -> bool {
        let 範囲 = |始め: u32, 長さ: u32| {
            let 始め = 整数の物理画素(始め)?;
            Some(始め..始め.足す(整数の物理画素(長さ)?)?)
        };
        let 横の範囲 = 範囲(矩形.原点().横(), 矩形.寸法().幅());
        let 縦の範囲 = 範囲(矩形.原点().縦(), 矩形.寸法().高さ());
        横の範囲.is_some_and(|範囲| 範囲.contains(&self.横)) && 縦の範囲.is_some_and(|範囲| 範囲.contains(&self.縦))
    }

    /// @explain @purpose @contract この位置を、矩形の左上から右と下へ測った位置へ写す。矩形の外の位置も写す(ブラシのドラッグは欄の外へ出ても続くため)。矩形の角が整数の物理画素の座標に収まらないか、差が有限でなければ無い。
    pub(crate) fn to矩形の中の位置(self, 矩形: シーンを描く矩形) -> Option<シーンビューの中の画素の位置> {
        let 右へ = self.横.引く(整数の物理画素(矩形.原点().横())?)?;
        let 下へ = self.縦.引く(整数の物理画素(矩形.原点().縦())?)?;
        Some(シーンビューの中の画素の位置::from左上から測った右と下(右へ, 下へ))
    }
}

// @explain 提示画像の中の整数の物理画素の座標か長さを、物理画素の実数にする。0〜65535に収まらなければ無い。
fn 整数の物理画素(値: u32) -> Option<物理画素の実数> {
    u16::try_from(値).ok().map(物理画素の実数::from整数の物理画素)
}
