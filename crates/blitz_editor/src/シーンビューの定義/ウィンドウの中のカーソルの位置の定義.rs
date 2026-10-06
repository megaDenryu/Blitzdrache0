//! ウィンドウの中のカーソルの位置: OSが知らせるカーソルの位置を、ウィンドウの内容の左上を原点とし、右と下へ物理画素の実数で測って持つ値。
//! winit の位置を受けるのは出来事を分ける1か所(`シーンビューが読む出来事`)だけであり、ほかの場所はこの型で受け渡す。

use blitz_chunk_editing_view::シーンビューの中の画素の位置;
use blitz_design::{M不変データ, M値オブジェクト};
use blitz_render::シーンを描く矩形;
use winit::dpi::PhysicalPosition;

/// ウィンドウの中のカーソルの位置とは、ウィンドウの内容の左上を原点として、右と下へ物理画素の実数で測ったカーソルの位置のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ウィンドウの中のカーソルの位置 {
    横: f64,
    縦: f64,
}

impl M不変データ for ウィンドウの中のカーソルの位置 {}
impl M値オブジェクト for ウィンドウの中のカーソルの位置 {}

impl ウィンドウの中のカーソルの位置 {
    /// winit が知らせた物理画素の位置から作る。
    pub(crate) fn winitの位置から作る(位置: PhysicalPosition<f64>) -> Self {
        Self { 横: 位置.x, 縦: 位置.y }
    }

    /// 直前の位置から右へ動いた物理画素の数。左へ動いたなら負である。
    pub(crate) fn 直前から横へ動いた画素(self, 直前: Self) -> f64 {
        self.横 - 直前.横
    }

    /// 直前の位置から下へ動いた物理画素の数。上へ動いたなら負である。
    pub(crate) fn 直前から縦へ動いた画素(self, 直前: Self) -> f64 {
        self.縦 - 直前.縦
    }

    /// この位置が、提示画像の中の矩形の上にあるか。矩形は左上の角を含み、右下の角を含まない。有限でない位置はどの矩形の上にも無い。
    pub(crate) fn 矩形の上か(self, 矩形: シーンを描く矩形) -> bool {
        let 左 = f64::from(矩形.原点().横());
        let 上 = f64::from(矩形.原点().縦());
        let 右 = 左 + f64::from(矩形.寸法().幅());
        let 下 = 上 + f64::from(矩形.寸法().高さ());
        (左..右).contains(&self.横) && (上..下).contains(&self.縦)
    }

    /// この位置を、矩形の左上から右と下へ測った位置へ写す。矩形の外の位置も写す(筆のドラッグは欄の外へ出ても続くため)。
    pub(crate) fn 矩形の中の位置へ写す(self, 矩形: シーンを描く矩形) -> シーンビューの中の画素の位置 {
        シーンビューの中の画素の位置::左上から測って作る(self.横 - f64::from(矩形.原点().横()), self.縦 - f64::from(矩形.原点().縦()))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use blitz_render::{シーンの描画寸法, シーンを描く矩形, 提示画像の中の物理画素の位置};
    use winit::dpi::PhysicalPosition;

    use super::ウィンドウの中のカーソルの位置;

    fn 位置(winitの位置: PhysicalPosition<f64>) -> ウィンドウの中のカーソルの位置 {
        ウィンドウの中のカーソルの位置::winitの位置から作る(winitの位置)
    }

    #[test]
    fn 矩形は左上の角を含み右下の角を含まない() {
        let 原点 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(10).縦の位置を置き換える(20);
        let 矩形 = シーンを描く矩形::生成する(原点, シーンの描画寸法::生成する(30, 40)).unwrap();
        assert!(位置(PhysicalPosition::new(10.0, 20.0)).矩形の上か(矩形));
        assert!(位置(PhysicalPosition::new(39.9, 59.9)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(40.0, 30.0)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(15.0, 60.0)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(9.9, 30.0)).矩形の上か(矩形));
        assert!(!位置(PhysicalPosition::new(f64::NAN, 30.0)).矩形の上か(矩形));
    }
}
