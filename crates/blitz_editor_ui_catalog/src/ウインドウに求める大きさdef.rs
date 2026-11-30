//! ウインドウに求める大きさ: カタログのウインドウを開くときに OS へ求める内側の大きさ。
//! 書き出しのときは決まった大きさを求める。OS が画面に合わせて大きさを抑えるか・拡大率がいくつかは、開くまで分からないため、カタログのウインドウが、書き出した絵ごとに、求めた大きさと実際の内側の大きさを並べて出す。
//! 参照: `_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md` の判断1。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use winit::dpi::LogicalSize;
use winit::window::WindowAttributes;

/// 書き出しのときに求める内側の大きさ(論理画素)。よく使われる画面の大きさであり、表が切れるかを確認するための最初の値である。
const 書き出し用の大きさ: LogicalSize<u32> = LogicalSize { width: 1920, height: 1080 };

/// ウインドウに求める大きさとは、カタログのウインドウを開くときに、内側の大きさを OS に任せるか、決まった論理画素の大きさを求めるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ウインドウに求める大きさ {
    /// 内側の大きさを OS に任せる(人が見る起動)。
    OSに任せる,
    /// 決まった論理画素の大きさを求める(書き出し)。
    論理画素の大きさ(LogicalSize<u32>),
}

impl M不変Data for ウインドウに求める大きさ {}
impl MValueObject for ウインドウに求める大きさ {}

impl ウインドウに求める大きさ {
    /// 書き出しのときに求める大きさ。
    pub(crate) const fn 書き出し用() -> Self {
        Self::論理画素の大きさ(書き出し用の大きさ)
    }

    /// ウインドウの属性へ、求める内側の大きさを設定して返す。OS に任せるときは属性を変えない。
    pub(crate) fn 属性へ大きさを設定する(self, 属性: WindowAttributes) -> WindowAttributes {
        match self {
            Self::OSに任せる => 属性,
            Self::論理画素の大きさ(大きさ) => 属性.with_inner_size(大きさ),
        }
    }
}

impl fmt::Display for ウインドウに求める大きさ {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OSに任せる => write!(フォーマッタ, "OS に任せた"),
            Self::論理画素の大きさ(大きさ) => write!(フォーマッタ, "{}x{}", 大きさ.width, 大きさ.height),
        }
    }
}
