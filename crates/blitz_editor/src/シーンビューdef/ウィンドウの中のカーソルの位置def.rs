//! ウィンドウの中のカーソルの位置: OSが知らせるカーソルの位置を、ウィンドウの内容の左上を原点とし、右と下へ物理画素の実数で測って持つ値。
//! winit の倍精度の位置を受けて物理画素の実数へ狭めるのは、この型の `from_winitの位置` の1か所だけであり、ほかの場所はこの型で受け渡す。

use blitz_chunk_editing_view::シーンビューの中の画素の位置;
use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;
use blitz_render::シーンを描く矩形;
use winit::dpi::PhysicalPosition;

/// ウィンドウの中のカーソルの位置とは、ウィンドウの内容の左上を原点として、右と下へ物理画素の実数で測ったカーソルの位置のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ウィンドウの中のカーソルの位置 {
    横: 物理画素の実数,
    縦: 物理画素の実数,
}

impl M不変Data for ウィンドウの中のカーソルの位置 {}
impl MValueObject for ウィンドウの中のカーソルの位置 {}

impl ウィンドウの中のカーソルの位置 {
    /// winit が知らせた物理画素の位置から作る。OSが単精度の有限の値に収まらない位置を知らせたら、カーソルの位置にならないため無い。
    pub(crate) fn from_winitの位置(位置: PhysicalPosition<f64>) -> Option<Self> {
        let 狭める = |値: f64| blitz_math::try_to単精度の無次元量(値).ok().and_then(物理画素の実数::new);
        Some(Self {
            横: 狭める(位置.x)?, 縦: 狭める(位置.y)?
        })
    }

    /// 直前の位置から右へ動いた物理画素の数。左へ動いたなら負である。差が有限でなければ無い。
    pub(crate) fn 直前から横へ動いた画素(self, 直前: Self) -> Option<物理画素の実数> {
        self.横.引く(直前.横)
    }

    /// 直前の位置から下へ動いた物理画素の数。上へ動いたなら負である。差が有限でなければ無い。
    pub(crate) fn 直前から縦へ動いた画素(self, 直前: Self) -> Option<物理画素の実数> {
        self.縦.引く(直前.縦)
    }

    /// この位置が、提示画像の中の矩形の上にあるか。矩形は左上の角を含み、右下の角を含まない。整数の物理画素の座標(0〜65535)に収まらない矩形の上には無い。
    pub(crate) fn 矩形の上か(self, 矩形: シーンを描く矩形) -> bool {
        let 範囲 = |始め: u32, 長さ: u32| {
            let 始め = 整数の物理画素(始め)?;
            Some(始め..始め.足す(整数の物理画素(長さ)?)?)
        };
        let 横の範囲 = 範囲(矩形.原点().横(), 矩形.寸法().幅());
        let 縦の範囲 = 範囲(矩形.原点().縦(), 矩形.寸法().高さ());
        横の範囲.is_some_and(|範囲| 範囲.contains(&self.横)) && 縦の範囲.is_some_and(|範囲| 範囲.contains(&self.縦))
    }

    /// この位置を、矩形の左上から右と下へ測った位置へ写す。矩形の外の位置も写す(筆のドラッグは欄の外へ出ても続くため)。矩形の角が整数の物理画素の座標に収まらないか、差が有限でなければ無い。
    pub(crate) fn to矩形の中の位置(self, 矩形: シーンを描く矩形) -> Option<シーンビューの中の画素の位置> {
        let 右へ = self.横.引く(整数の物理画素(矩形.原点().横())?)?;
        let 下へ = self.縦.引く(整数の物理画素(矩形.原点().縦())?)?;
        Some(シーンビューの中の画素の位置::左上から測って作る(右へ, 下へ))
    }
}

// 提示画像の中の整数の物理画素の座標か長さを、物理画素の実数にする。0〜65535に収まらなければ無い。
fn 整数の物理画素(値: u32) -> Option<物理画素の実数> {
    u16::try_from(値).ok().map(物理画素の実数::from整数の物理画素)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use blitz_render::{シーンの描画寸法, シーンを描く矩形, 提示画像の中の物理画素の位置};
    use winit::dpi::PhysicalPosition;

    use super::ウィンドウの中のカーソルの位置;

    fn 位置(winitの位置: PhysicalPosition<f64>) -> ウィンドウの中のカーソルの位置 {
        ウィンドウの中のカーソルの位置::from_winitの位置(winitの位置).unwrap()
    }

    #[test]
    fn 矩形は左上の角を含み右下の角を含まない() {
        let 原点 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(10).縦の位置を置き換える(20);
        let 矩形 = シーンを描く矩形::try_new(原点, シーンの描画寸法::new(30, 40)).unwrap();
        assert!(位置(PhysicalPosition::new(10.0, 20.0)).矩形の上か(矩形));
        assert!(位置(PhysicalPosition::new(39.9, 59.9)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(40.0, 30.0)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(15.0, 60.0)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(9.9, 30.0)).矩形の上か(矩形));
    }

    #[test]
    fn 有限でない位置と単精度に収まらない位置はカーソルの位置にならない() {
        for 横 in [f64::NAN, f64::INFINITY, 1.0e300] {
            assert_eq!(ウィンドウの中のカーソルの位置::from_winitの位置(PhysicalPosition::new(横, 30.0)), None);
        }
    }
}
