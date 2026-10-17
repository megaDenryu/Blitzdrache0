//! 読み戻した提示画像の観測の試験の準備: UIを重ねない画像で画素の判定を確かめる試験が、UIが何も描かなかった観測を組む口。
//! 観測は範囲を借りて持つため、何も覆わない範囲を試験のあいだ生きる1つの値として置き、どの観測もそれを借りる。

use std::sync::LazyLock;

use blitz_display::アプリのウインドウdef::UIを描いた範囲;

use super::super::super::super::提示画像の画素の判定::画素を読める提示画像;
use super::読み戻した提示画像の観測;

static 何も覆わない範囲: LazyLock<UIを描いた範囲> = LazyLock::new(UIを描いた範囲::default);

impl<'画像> 読み戻した提示画像の観測<'画像> {
    /// UIを描いていない提示画像(読み戻さなければ無い)から作る。UIを重ねない画像で画素の判定を確かめる試験が使う。
    pub(crate) fn fromuiの無い画像(画像: Option<&'画像 dyn 画素を読める提示画像>) -> Self {
        Self::from読み戻した画像とuiを描いた範囲(画像, Some(&*何も覆わない範囲))
    }
}
